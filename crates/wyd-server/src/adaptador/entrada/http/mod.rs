//! HTTP de entrada: sondas, status, controle administrativo e métricas.

pub mod controle;
pub mod metricas;
pub mod saude;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use crate::porta::metricas::Metricas;

use controle::Controle;
use saude::{MetricasNulas, Prontidao};

fn atender(
    mut conexao: TcpStream,
    prontidao: &Prontidao,
    contagens: &[usize],
    controle: Option<&Controle>,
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
    let caminho = linha.split_whitespace().nth(1).unwrap_or("");
    let resposta = if caminho == "/internal/v1/control" {
        controle.map_or_else(
            || saude::avaliar_interna(linha.trim_end(), pronto, contagens, metricas),
            |controle| controle.atender(&bruto),
        )
    } else {
        saude::avaliar_interna(linha.trim_end(), pronto, contagens, metricas)
    };
    conexao.write_all(resposta.para_wire().as_bytes())?;
    conexao.flush()
}

/// Escuta `endereco` publicando sondas e o controle administrativo no mesmo listener.
pub fn servir_com_controle(
    endereco: &str,
    pronto: bool,
    contagens: Vec<usize>,
    controle: Arc<Controle>,
) -> std::io::Result<()> {
    let prontidao = Prontidao::nova(1);
    if pronto {
        prontidao.marcar();
    }
    servir_com_controle_estado(
        endereco,
        Arc::new(prontidao),
        contagens,
        controle,
        Arc::new(MetricasNulas),
    )
}

/// Escuta `endereco` lendo a prontidão e publicando sondas, controle e métricas.
pub fn servir_com_controle_estado(
    endereco: &str,
    prontidao: Arc<Prontidao>,
    contagens: Vec<usize>,
    controle: Arc<Controle>,
    metricas: Arc<dyn Metricas>,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                let contagens = contagens.clone();
                let controle = Arc::clone(&controle);
                let prontidao = Arc::clone(&prontidao);
                let metricas = Arc::clone(&metricas);
                std::thread::spawn(move || {
                    let _ = atender(
                        conexao,
                        &prontidao,
                        &contagens,
                        Some(&controle),
                        metricas.as_ref(),
                    );
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}
