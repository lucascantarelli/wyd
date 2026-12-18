//! Sonda TCP de saúde — o `GET /health` que o `HEALTHCHECK` do container faz (`N4`).
//!
//! O `wyd-admin` e o `wyd-server` falam com o próprio processo por TCP depois do boot:
//! sem o cliente HTTP na imagem, a sonda é uma conexão mais uma linha de status. A
//! implementação mora aqui, uma vez só, porque os dois serviços usam o mesmo contrato
//! (`ORG-03` da pauta do `wyd-ops`) e uma correção em uma cópia não chegava na outra.

use std::io;
use std::time::Duration;

use crate::adaptador::tokio::cliente::conectar_com_prazo;
use crate::adaptador::tokio::conexao::RuntimeTokio;
use crate::error::Erro;
use crate::modelo::perfil::PerfilDeRede;
use crate::porta::transporte::Transporte;

/// Verdadeiro quando a linha de status HTTP é 200.
#[must_use]
pub fn status_ok(linha: &str) -> bool {
    linha.starts_with("HTTP/1.1 200") || linha.starts_with("HTTP/1.0 200")
}

/// Sonda o próprio processo por TCP em `endereco` — usada pelo `HEALTHCHECK` do container.
///
/// Envia `GET /health` e devolve `Ok(true)` quando a linha de status é 200. Usa o prazo
/// da fase de handshake do [`PerfilDeRede::medido`] para conectar, escrever pelo
/// [`Transporte::escrever_com_timeout`] e ler a linha de status. Erro de conexão, de
/// escrita, de leitura ou de prazo volta no [`std::io::Result`]: o chamador decide se
/// aquilo reprova o processo.
pub fn sondar(endereco: &str) -> std::io::Result<bool> {
    sondar_caminho(endereco, "/health")
}

/// Sonda um caminho HTTP por TCP com o prazo do perfil medido.
///
/// Monta `GET <caminho> HTTP/1.1`, escreve por [`Transporte::escrever_com_timeout`]
/// e lê a linha de status com o mesmo prazo. Usada por `sondar` (`/health`) e pela
/// prontidão do `wyd-server` (`/ready`).
pub fn sondar_caminho(endereco: &str, caminho: &str) -> std::io::Result<bool> {
    let endereco = endereco.to_owned();
    let caminho = caminho.to_owned();
    std::thread::spawn(move || sondar_bloqueante(&endereco, &caminho))
        .join()
        .map_err(|_| io::Error::other("sonda encerrou sem resposta"))?
}

fn sondar_bloqueante(endereco: &str, caminho: &str) -> std::io::Result<bool> {
    let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_handshake_ms);
    let runtime = RuntimeTokio::novo().map_err(erro_de_io)?;
    let resultado = runtime.bloquear(async move {
        let mut conexao = conectar_com_prazo(endereco, prazo).await?;
        let pedido =
            format!("GET {caminho} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
        Transporte::escrever_com_timeout(&mut conexao, pedido.as_bytes(), prazo).await?;
        let mut linha = Vec::new();
        let mut bloco = [0u8; 128];
        while linha.len() < 1024 {
            let lidos = Transporte::ler_com_timeout(&mut conexao, &mut bloco, prazo).await?;
            if lidos == 0 {
                break;
            }
            linha.extend_from_slice(&bloco[..lidos]);
            if linha.contains(&b'\n') {
                break;
            }
        }
        let _ = Transporte::encerrar(&mut conexao).await;
        let texto = String::from_utf8_lossy(&linha);
        Ok::<bool, Erro>(status_ok(texto.lines().next().unwrap_or("")))
    });
    resultado.map_err(erro_de_io)
}

fn erro_de_io(erro: Erro) -> std::io::Error {
    match erro {
        Erro::Io(erro) => erro,
        Erro::Timeout { operacao } => std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            format!("sonda excedeu o prazo em {operacao}"),
        ),
        outro => std::io::Error::other(outro.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_ok_reconhece_apenas_200() {
        assert!(status_ok("HTTP/1.1 200 OK\r\n"));
        assert!(status_ok("HTTP/1.0 200 OK\r\n"));
        assert!(!status_ok("HTTP/1.1 503 Service Unavailable\r\n"));
        assert!(!status_ok(""));
    }

    #[test]
    fn sondar_le_a_linha_de_status_do_proprio_processo() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("porta livre");
        let endereco = listener.local_addr().expect("endereço").to_string();
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        let servidor = std::thread::spawn(move || {
            let runtime = RuntimeTokio::novo().expect("runtime");
            let listener = runtime.listener_de_std(listener).expect("listener");
            runtime.bloquear(async move {
                let (mut conexao, _) = listener.aceitar().await.expect("conexão");
                let mut pedido = Vec::new();
                let mut bloco = [0u8; 128];
                while !pedido.contains(&b'\n') {
                    let lidos = Transporte::ler_com_timeout(&mut conexao, &mut bloco, prazo)
                        .await
                        .expect("pedido");
                    assert!(lidos > 0, "EOF antes do pedido");
                    pedido.extend_from_slice(&bloco[..lidos]);
                }
                let texto = String::from_utf8_lossy(&pedido);
                assert!(texto.starts_with("GET /health"), "pedido: {texto}");
                Transporte::escrever_com_timeout(&mut conexao, b"HTTP/1.1 200 OK\r\n\r\n", prazo)
                    .await
                    .expect("resposta");
            });
        });
        assert!(sondar(&endereco).expect("conexão aceita"));
        servidor.join().expect("thread da sonda");
    }
}
