//! Convivência sintética (`RF-BOT-003`): N clientes simultâneos, presença estável.
//!
//! Cada cliente abre uma conexão e verifica `/health`; a barreira garante que todos
//! partem juntos. O resultado é quantos ficaram saudáveis e quantos falharam, sem
//! `sleep` e sem estado global entre execuções.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Barrier};
use std::time::Duration;

use crate::config::Alvo;

/// Resultado da convivência.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Presenca {
    /// Clientes que responderam 200.
    pub saudaveis: usize,
    /// Clientes que falharam.
    pub falhos: usize,
}

/// Executa `clientes` conexões simultâneas.
#[must_use]
pub fn executar(alvo: Alvo, clientes: usize, timeout: Duration) -> Presenca {
    let clientes = clientes.max(1);
    let barreira = Arc::new(Barrier::new(clientes));
    let mut handles = Vec::with_capacity(clientes);
    for _ in 0..clientes {
        let barreira = Arc::clone(&barreira);
        handles.push(std::thread::spawn(move || {
            barreira.wait();
            let mut stream = match TcpStream::connect_timeout(&alvo.endereco, timeout) {
                Ok(stream) => stream,
                Err(_) => return false,
            };
            let _ = stream.set_read_timeout(Some(timeout));
            if stream
                .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .is_err()
            {
                return false;
            }
            let mut resposta = String::new();
            stream.read_to_string(&mut resposta).is_ok() && resposta.starts_with("HTTP/1.1 200")
        }));
    }
    let saudaveis = handles
        .into_iter()
        .map(|handle| handle.join().unwrap_or(false))
        .filter(|ok| *ok)
        .count();
    Presenca {
        saudaveis,
        falhos: clientes - saudaveis,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn todos_os_clientes_ficam_saudaveis() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        let servidor = std::thread::spawn(move || {
            for stream in listener.incoming().take(4) {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
                );
            }
        });
        let presenca = executar(Alvo { endereco }, 4, Duration::from_millis(500));
        assert_eq!(
            presenca,
            Presenca {
                saudaveis: 4,
                falhos: 0
            }
        );
        servidor.join().unwrap();
    }

    #[test]
    fn alvo_ausente_conta_falhas() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        drop(listener);
        let presenca = executar(Alvo { endereco }, 2, Duration::from_millis(100));
        assert_eq!(
            presenca,
            Presenca {
                saudaveis: 0,
                falhos: 2
            }
        );
    }
}
