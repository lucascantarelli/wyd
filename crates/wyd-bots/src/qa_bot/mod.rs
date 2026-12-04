//! Cenário de QA de processo (`RF-BOT-001`).
//!
//! O fio de jogo ainda não existe (`LPRT-03`/EPROD), então o cenário disponível é o que o
//! `wyd-server` publica hoje: `/health` e `/ready`. O bot não afirma login nem entrada em
//! cena; ele falha de forma explícita se a rota esperada não responder. Quando o EPROD
//! abrir, o mesmo executor recebe passos de handshake sem mudar o relatório.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::config::Alvo;
use crate::reporting::{PassoQa, RelatorioQa};

/// Um passo esperado do cenário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passo {
    /// Rota HTTP.
    pub rota: &'static str,
    /// Status esperado.
    pub esperado: u16,
}

/// Cenário de prontidão do processo.
pub const CENARIO_PROCESSO: [Passo; 2] = [
    Passo {
        rota: "/health",
        esperado: 200,
    },
    Passo {
        rota: "/ready",
        esperado: 200,
    },
];

/// Executa o cenário, parando no primeiro erro.
#[must_use]
pub fn executar(alvo: Alvo, passos: &[Passo], timeout: Duration) -> RelatorioQa {
    let mut observados = Vec::with_capacity(passos.len());
    let mut falha = None;
    for passo in passos {
        let inicio = Instant::now();
        match requisitar(alvo, passo.rota, timeout) {
            Ok(status) => {
                let latencia = millis(inicio.elapsed());
                observados.push(PassoQa {
                    rota: passo.rota.to_string(),
                    esperado: passo.esperado,
                    obtido: Some(status),
                    latencia_ms: latencia,
                });
                if status != passo.esperado {
                    falha = Some(format!("{} retornou {status}", passo.rota));
                    break;
                }
            }
            Err(erro) => {
                observados.push(PassoQa {
                    rota: passo.rota.to_string(),
                    esperado: passo.esperado,
                    obtido: None,
                    latencia_ms: millis(inicio.elapsed()),
                });
                falha = Some(format!("{}: {erro}", passo.rota));
                break;
            }
        }
    }
    RelatorioQa {
        passos: observados,
        falha,
    }
}

fn requisitar(alvo: Alvo, rota: &str, timeout: Duration) -> Result<u16, String> {
    let mut stream =
        TcpStream::connect_timeout(&alvo.endereco, timeout).map_err(|e| format!("conexão: {e}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| format!("timeout de leitura: {e}"))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| format!("timeout de escrita: {e}"))?;
    let requisicao = format!(
        "GET {rota} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        alvo.endereco
    );
    stream
        .write_all(requisicao.as_bytes())
        .map_err(|e| format!("escrita: {e}"))?;
    let mut resposta = String::new();
    stream
        .read_to_string(&mut resposta)
        .map_err(|e| format!("leitura: {e}"))?;
    let linha = resposta.lines().next().ok_or("resposta vazia")?;
    let status = linha
        .split_whitespace()
        .nth(1)
        .ok_or("status ausente")?
        .parse::<u16>()
        .map_err(|_| format!("status inválido: {linha}"))?;
    Ok(status)
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn servidor(status: &'static str, atendimentos: usize) -> (Alvo, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming().take(atendimentos) {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let corpo = "{\"ok\":true}";
                let resposta = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                );
                let _ = stream.write_all(resposta.as_bytes());
            }
        });
        (Alvo { endereco }, handle)
    }

    #[test]
    fn cenario_de_processo_passa_contra_200() {
        let (alvo, servidor) = servidor("200", 2);
        let relatorio = executar(alvo, &CENARIO_PROCESSO, Duration::from_millis(500));
        assert!(relatorio.passou(), "{}", relatorio.texto());
        assert_eq!(relatorio.passos.len(), 2);
        servidor.join().unwrap();
    }

    #[test]
    fn status_errado_falha_e_para() {
        let (alvo, servidor) = servidor("503", 1);
        let relatorio = executar(alvo, &CENARIO_PROCESSO, Duration::from_millis(500));
        assert!(!relatorio.passou());
        assert_eq!(relatorio.passos.len(), 1);
        assert!(relatorio.falha.unwrap().contains("503"));
        servidor.join().unwrap();
    }
}
