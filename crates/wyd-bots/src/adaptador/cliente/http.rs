//! Cliente HTTP/1.1 cru de processo (`B3`).
//!
//! Implementa [`PortaDeCliente`] para o que o `wyd-server` publica hoje
//! (`/health`, `/ready`). O cliente CPSock da `B4` entra como outro adaptador da
//! mesma porta, sem mudar os casos de uso.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::porta::ambiente::Alvo;
use crate::porta::cliente_jogo::PortaDeCliente;

/// Cliente HTTP associado a um alvo já validado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClienteHttp {
    alvo: Alvo,
}

impl ClienteHttp {
    /// Cria o cliente para o alvo informado.
    #[must_use]
    pub fn novo(alvo: Alvo) -> Self {
        Self { alvo }
    }
}

impl PortaDeCliente for ClienteHttp {
    fn status(&self, rota: &str, timeout: Duration) -> Result<u16, String> {
        let host = self.alvo.endereco.to_string();
        requisitar_status(self.alvo, rota, &host, timeout)
    }
}

fn requisitar_status(alvo: Alvo, rota: &str, host: &str, timeout: Duration) -> Result<u16, String> {
    let mut stream =
        TcpStream::connect_timeout(&alvo.endereco, timeout).map_err(|e| format!("conexão: {e}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| format!("timeout de leitura: {e}"))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| format!("timeout de escrita: {e}"))?;
    let requisicao = format!("GET {rota} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(requisicao.as_bytes())
        .map_err(|e| format!("escrita: {e}"))?;
    let mut resposta = String::new();
    stream
        .read_to_string(&mut resposta)
        .map_err(|e| format!("leitura: {e}"))?;
    status(&resposta)
}

fn status(resposta: &str) -> Result<u16, String> {
    let linha = resposta.lines().next().ok_or("resposta vazia")?;
    linha
        .split_whitespace()
        .nth(1)
        .ok_or("status ausente")?
        .parse::<u16>()
        .map_err(|_| format!("status inválido: {linha}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::mpsc;

    #[test]
    fn requisitar_envia_rota_e_devolve_status() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        let servidor = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let lidos = stream.read(&mut buf).unwrap();
            tx.send(String::from_utf8_lossy(&buf[..lidos]).into_owned())
                .unwrap();
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
                )
                .unwrap();
        });
        let cliente = ClienteHttp::novo(Alvo { endereco });
        let obtido = cliente
            .status("/ready", Duration::from_millis(500))
            .expect("resposta válida");
        assert_eq!(obtido, 200);
        let requisicao = rx.recv().unwrap();
        assert!(requisicao.starts_with(&format!("GET /ready HTTP/1.1\r\nHost: {endereco}\r\n")));
        servidor.join().unwrap();
    }

    #[test]
    fn status_recusa_resposta_vazia_sem_status_e_invalida() {
        assert_eq!(status(""), Err("resposta vazia".to_string()));
        assert_eq!(status("HTTP/1.1\r\n"), Err("status ausente".to_string()));
        assert_eq!(
            status("HTTP/1.1 abc OK\r\n"),
            Err("status inválido: HTTP/1.1 abc OK".to_string())
        );
        assert_eq!(status("HTTP/1.1 503 Service Unavailable\r\n"), Ok(503));
    }
}
