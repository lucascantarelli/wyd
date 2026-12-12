//! Testes do cliente de controle.

use super::cliente_controle::*;
use super::configuracao::*;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::controle::transmissao::EscopoBroadcast;
use serde_json::{json, Value};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn servidor_fake(
    entregues: u32,
    corpo_esperado: Value,
) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut dados = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let n = socket.read(&mut buffer).await.unwrap();
            if n == 0 {
                break;
            }
            dados.extend_from_slice(&buffer[..n]);
            if let Some(fim) = dados.windows(4).position(|janela| janela == b"\r\n\r\n") {
                let cabecalhos = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
                let tamanho = cabecalhos
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.trim()
                            .eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                while dados.len() < fim + 4 + tamanho {
                    let n = socket.read(&mut buffer).await.unwrap();
                    if n == 0 {
                        break;
                    }
                    dados.extend_from_slice(&buffer[..n]);
                }
                break;
            }
        }
        let texto = String::from_utf8_lossy(&dados).to_string();
        let corpo = texto
            .split_once("\r\n\r\n")
            .map(|(_, corpo)| corpo)
            .unwrap_or("");
        let recebido: Value = serde_json::from_str(corpo).unwrap();
        assert_eq!(recebido, corpo_esperado);
        let resposta = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                json!({ "delivered_to": entregues }).to_string().len(),
                json!({ "delivered_to": entregues })
            );
        socket.write_all(resposta.as_bytes()).await.unwrap();
        texto
    });
    (format!("http://{endereco}/internal/v1/control"), handle)
}

#[test]
fn config_le_mapa_e_redige_token() {
    let config = ConfigControle::de_texto(
        "1:1=http://127.0.0.1:7101/internal/v1/control",
        "segredo-de-teste",
    )
    .unwrap();
    assert_eq!(
        config.destino(1, 1),
        Some("http://127.0.0.1:7101/internal/v1/control")
    );
    assert!(!format!("{config:?}").contains("segredo-de-teste"));
    assert_eq!(
        ConfigControle::de_texto("1:1=https://127.0.0.1/x", "").unwrap_err(),
        ErroConfigControle::TokenAusente
    );
}

#[test]
fn config_recusa_entrada_fora_do_contrato() {
    for urls in [
        "1:1",
        "10:1=http://127.0.0.1/x",
        "1:0=http://127.0.0.1/x",
        "1:1=ftp://127.0.0.1/x",
        "1:1=http://usuario:senha@127.0.0.1/x",
        "1:1=http://127.0.0.1/x,1:1=http://127.0.0.1/y",
    ] {
        assert_eq!(
            ConfigControle::de_texto(urls, "segredo").unwrap_err(),
            ErroConfigControle::Entrada,
            "{urls}"
        );
    }
}

#[tokio::test]
async fn kick_envia_corpo_e_le_ack() {
    let (url, servidor) = servidor_fake(1, json!({ "action": "kick", "session_id": 88 })).await;
    let config = ConfigControle::de_texto(&format!("1:2={url}"), "segredo-de-teste").unwrap();
    let cliente = ClienteControle::novo(config).unwrap();
    assert_eq!(cliente.kick(1, 2, 88).await, Ok(1));
    let texto = servidor.await.unwrap();
    let minusculo = texto.to_ascii_lowercase();
    assert!(minusculo.contains("authorization: bearer segredo-de-teste"));
    assert!(texto.contains("POST /internal/v1/control HTTP/1.1"));
}

#[tokio::test]
async fn broadcast_all_soma_processos() {
    let (url1, servidor1) = servidor_fake(
        2,
        json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
    )
    .await;
    let (url2, servidor2) = servidor_fake(
        3,
        json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
    )
    .await;
    let config =
        ConfigControle::de_texto(&format!("1:1={url1},1:2={url2}"), "segredo-de-teste").unwrap();
    let cliente = ClienteControle::novo(config).unwrap();
    assert_eq!(
        cliente.broadcast(EscopoBroadcast::Todos, "reinício").await,
        Ok(5)
    );
    servidor1.await.unwrap();
    servidor2.await.unwrap();
}
