//! HTTP de entrada: sondas, status, controle administrativo (TLS) e métricas.

pub mod controle;
pub mod controle_tls;
pub mod metricas;
pub mod saude;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use crate::porta::metricas::Metricas;

use saude::{MetricasNulas, Prontidao, Resposta};

/// Teto total de cabeçalhos aceitos nos listeners HTTP de sondas e métricas.
pub(super) const MAX_CABECALHO: usize = 16 * 1024;
/// Teto do corpo aceito nas sondas; o endpoint de controle tem o próprio `MAX_CORPO`.
const MAX_CORPO_SONDAS: usize = 8 * 1024;
/// Prazo curto da leitura e da escrita de uma conexão HTTP.
pub(super) const PRAZO_HTTP: Duration = Duration::from_secs(2);

fn atender(
    mut conexao: TcpStream,
    prontidao: &Prontidao,
    contagens: &[usize],
    metricas: &dyn Metricas,
) -> std::io::Result<()> {
    let _ = conexao.set_read_timeout(Some(PRAZO_HTTP));
    let _ = conexao.set_write_timeout(Some(PRAZO_HTTP));
    let mut leitor = BufReader::new((&conexao).take((MAX_CABECALHO + MAX_CORPO_SONDAS) as u64));
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    if linha.len() > MAX_CABECALHO {
        return responder(
            &mut conexao,
            Resposta {
                status: 413,
                corpo: String::from("{\"erro\":\"cabecalho_grande\"}"),
            },
        );
    }
    let mut tamanho_cabecalho = linha.len();
    let mut tamanho_corpo = 0usize;
    loop {
        let mut cabecalho = String::new();
        if leitor.read_line(&mut cabecalho)? == 0 {
            break;
        }
        tamanho_cabecalho += cabecalho.len();
        if tamanho_cabecalho > MAX_CABECALHO {
            return responder(
                &mut conexao,
                Resposta {
                    status: 413,
                    corpo: String::from("{\"erro\":\"cabecalho_grande\"}"),
                },
            );
        }
        if cabecalho == "\r\n" || cabecalho == "\n" {
            break;
        }
        if let Some((nome, valor)) = cabecalho.split_once(':') {
            if nome.eq_ignore_ascii_case("content-length") {
                tamanho_corpo = valor.trim().parse().unwrap_or(0);
                if tamanho_corpo > MAX_CORPO_SONDAS {
                    return responder(
                        &mut conexao,
                        Resposta {
                            status: 413,
                            corpo: String::from("{\"erro\":\"corpo_grande\"}"),
                        },
                    );
                }
            }
        }
    }
    if tamanho_corpo > 0 {
        let mut corpo = vec![0u8; tamanho_corpo];
        leitor.read_exact(&mut corpo)?;
    }
    let pronto = prontidao.esta_pronta();
    let resposta = saude::avaliar_interna(linha.trim_end(), pronto, contagens, metricas);
    responder(&mut conexao, resposta)
}

fn responder(conexao: &mut TcpStream, resposta: Resposta) -> std::io::Result<()> {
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
    servir_sondas_em(listener, prontidao, contagens, metricas)
}

/// Serve as sondas no listener já vinculado até o processo terminar; não retorna.
pub fn servir_sondas_em(
    listener: TcpListener,
    prontidao: Arc<Prontidao>,
    contagens: Vec<usize>,
    metricas: Arc<dyn Metricas>,
) -> ! {
    loop {
        let Ok((conexao, _)) = listener.accept() else {
            continue;
        };
        let contagens = contagens.clone();
        let prontidao = Arc::clone(&prontidao);
        let metricas = Arc::clone(&metricas);
        std::thread::spawn(move || {
            let _ = atender(conexao, &prontidao, &contagens, metricas.as_ref());
        });
    }
}
