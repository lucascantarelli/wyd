//! Servidor TCP: aceita conexão e serve HTTP/1.1.

use super::autenticacao::ConfigAuth;
use super::despacho::{avaliar, avaliar_com_banco_e_controle};
use super::requisicao::{content_length, encontrar};
use crate::adaptadores::saida::wyd_server::cliente_controle::ClienteControle;
use crate::bootstrap::banco::Banco;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener as TokioTcpListener, TcpStream as TokioTcpStream};

fn atender(mut conexao: TcpStream, pronto: bool) -> std::io::Result<()> {
    let mut leitor = BufReader::new(&conexao);
    let mut requisicao = String::new();
    loop {
        let mut linha = String::new();
        let n = leitor.read_line(&mut linha)?;
        if n == 0 {
            break;
        }
        requisicao.push_str(&linha);
        if linha == "\r\n" || linha == "\n" {
            break;
        }
    }
    let resposta = avaliar(requisicao.trim_end(), pronto);
    conexao.write_all(resposta.para_wire().as_bytes())?;
    conexao.flush()
}

async fn atender_com_banco(
    mut conexao: TokioTcpStream,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    let requisicao = ler_requisicao(&mut conexao).await?;
    let resposta = avaliar_com_banco_e_controle(&requisicao, &banco, &config, &controle).await;
    conexao.write_all(resposta.para_wire().as_bytes()).await?;
    conexao.flush().await
}

async fn ler_requisicao(conexao: &mut TokioTcpStream) -> std::io::Result<String> {
    let mut dados = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let n = conexao.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        dados.extend_from_slice(&buffer[..n]);
        if let Some(fim) = encontrar(&dados, b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
            let tamanho = content_length(&headers).unwrap_or(0);
            while dados.len() < fim + 4 + tamanho {
                let n = conexao.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buffer[..n]);
            }
            break;
        }
    }
    Ok(String::from_utf8_lossy(&dados).to_string())
}

/// Escuta `endereco` e atende as sondas em memória até o processo encerrar.
///
/// Produção usa `servir_com_banco`; esta função existe para os testes de fumaça.
pub fn servir(endereco: &str, pronto: bool) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                std::thread::spawn(move || {
                    let _ = atender(conexao, pronto);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

/// Escuta `endereco` e atende as rotas do contrato com o pool de [`Banco`].
pub async fn servir_com_banco(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
) -> std::io::Result<()> {
    servir_com_banco_e_controle(endereco, banco, config, ClienteControle::indisponivel()).await
}

/// Escuta `endereco` e atende as rotas com pool e cliente de controle.
pub async fn servir_com_banco_e_controle(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    let listener = TokioTcpListener::bind(endereco).await?;
    loop {
        let (conexao, _) = listener.accept().await?;
        let banco = banco.clone();
        let config = config.clone();
        let controle = controle.clone();
        tokio::spawn(async move {
            let _ = atender_com_banco(conexao, banco, config, controle).await;
        });
    }
}
