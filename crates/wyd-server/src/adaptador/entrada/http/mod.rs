//! HTTP de entrada: sondas, status, controle administrativo (TLS) e métricas.

pub mod controle;
pub mod controle_tls;
pub mod metricas;
pub mod saude;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use crate::porta::metricas::Metricas;

use saude::{MetricasNulas, Prontidao};

fn atender(
    mut conexao: TcpStream,
    prontidao: &Prontidao,
    contagens: &[usize],
    metricas: &dyn Metricas,
) -> std::io::Result<()> {
    let pronto = prontidao.esta_pronta();
    let mut leitor = BufReader::new(&conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    let mut bruto = linha.clone();
    let mut tamanho_corpo = 0usize;
    loop {
        let mut cabecalho = String::new();
        if leitor.read_line(&mut cabecalho)? == 0 {
            break;
        }
        bruto.push_str(&cabecalho);
        if cabecalho == "\r\n" || cabecalho == "\n" {
            break;
        }
        if let Some((nome, valor)) = cabecalho.split_once(':') {
            if nome.eq_ignore_ascii_case("content-length") {
                tamanho_corpo = valor.trim().parse().unwrap_or(0);
            }
        }
    }
    if tamanho_corpo > 0 {
        let mut corpo = vec![0u8; tamanho_corpo];
        leitor.read_exact(&mut corpo)?;
        bruto.push_str(&String::from_utf8_lossy(&corpo));
    }
    let resposta = saude::avaliar_interna(linha.trim_end(), pronto, contagens, metricas);
    conexao.write_all(resposta.para_wire().as_bytes())?;
    conexao.flush()
}

/// Escuta `endereco` publicando só as sondas HTTP (`/health`, `/ready`, `/serv00.htm`).
pub fn servir_sondas(endereco: &str, pronto: bool, contagens: Vec<usize>) -> std::io::Result<()> {
    let prontidao = Prontidao::nova(1);
    if pronto {
        prontidao.marcar();
    }
    servir_sondas_estado(
        endereco,
        Arc::new(prontidao),
        contagens,
        Arc::new(MetricasNulas),
    )
}

/// Escuta `endereco` lendo a prontidão e publicando só as sondas HTTP e `/serv00.htm`.
///
/// O controle administrativo vive noutro listener, com TLS e certificado de cliente
/// obrigatório (`controle_tls`); nesta porta ele responde `404` e não aceita comando.
pub fn servir_sondas_estado(
    endereco: &str,
    prontidao: Arc<Prontidao>,
    contagens: Vec<usize>,
    metricas: Arc<dyn Metricas>,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                let contagens = contagens.clone();
                let prontidao = Arc::clone(&prontidao);
                let metricas = Arc::clone(&metricas);
                std::thread::spawn(move || {
                    let _ = atender(conexao, &prontidao, &contagens, metricas.as_ref());
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}
