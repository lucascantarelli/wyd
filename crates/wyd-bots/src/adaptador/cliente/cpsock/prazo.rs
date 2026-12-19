//! Prazo total das operações do cliente CPSock.
//!
//! Conexão, escrita e leitura compartilham o mesmo limite; cada bloco recebe
//! só o tempo restante, então um servidor lento ou em conta-gotas não estende
//! a operação além do prazo informado.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) struct Prazo {
    inicio: Instant,
    limite: Duration,
}

impl Prazo {
    pub(super) fn novo(limite: Duration) -> Self {
        Self {
            inicio: Instant::now(),
            limite,
        }
    }

    pub(super) fn restante(self) -> Result<Duration, String> {
        let restante = self
            .limite
            .checked_sub(self.inicio.elapsed())
            .unwrap_or_default();
        if restante.is_zero() {
            return Err("prazo total esgotado".to_string());
        }
        Ok(restante)
    }

    pub(super) fn escrever(
        self,
        stream: &mut TcpStream,
        dados: &[u8],
        erro: &str,
    ) -> Result<(), String> {
        let mut enviados = 0;
        while enviados < dados.len() {
            stream
                .set_write_timeout(Some(self.restante()?))
                .map_err(|e| format!("timeout de escrita: {e}"))?;
            match stream.write(&dados[enviados..]) {
                Ok(0) => return Err(format!("{erro}: conexão encerrada")),
                Ok(n) => enviados += n,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if estourou_prazo(&e) => {
                    return Err("prazo total esgotado".to_string());
                }
                Err(e) => return Err(format!("{erro}: {e}")),
            }
        }
        Ok(())
    }

    pub(super) fn ler_exato(
        self,
        stream: &mut TcpStream,
        destino: &mut [u8],
        erro: &str,
    ) -> Result<(), String> {
        let mut lidos = 0;
        while lidos < destino.len() {
            stream
                .set_read_timeout(Some(self.restante()?))
                .map_err(|e| format!("timeout de leitura: {e}"))?;
            match stream.read(&mut destino[lidos..]) {
                Ok(0) => return Err(format!("{erro}: conexão encerrada")),
                Ok(n) => lidos += n,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if estourou_prazo(&e) => {
                    return Err("prazo total esgotado".to_string());
                }
                Err(e) => return Err(format!("{erro}: {e}")),
            }
        }
        Ok(())
    }
}

fn estourou_prazo(erro: &std::io::Error) -> bool {
    matches!(erro.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
}
