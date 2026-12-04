//! Carga concorrente (`RF-BOT-002`): N conexões, uma resposta cada, P50/P95 reais.
//!
//! Cada thread abre uma conexão, envia `GET /health` e mede a latência até o status. Não
//! há `sleep` de sincronização: as threads são unidas e o relatório é calculado da
//! amostra. Status diferente de 200 conta como erro, assim como conexão e timeout.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use crate::config::{Alvo, PerfilCarga};
use crate::reporting::RelatorioCarga;

/// Executa a carga e devolve o agregado.
pub fn executar(alvo: Alvo, perfil: PerfilCarga) -> Result<RelatorioCarga, String> {
    let perfil = perfil.validar()?;
    let barreira = Arc::new(Barrier::new(perfil.conexoes));
    let timeout = Duration::from_millis(perfil.timeout_ms);
    let mut handles = Vec::with_capacity(perfil.conexoes);
    for _ in 0..perfil.conexoes {
        let barreira = Arc::clone(&barreira);
        handles.push(std::thread::spawn(move || {
            barreira.wait();
            let inicio = Instant::now();
            let status = requisitar(alvo, timeout);
            let latencia = u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX);
            (status, latencia)
        }));
    }
    let mut latencias = Vec::with_capacity(perfil.conexoes);
    let mut sucesso = 0;
    let mut erros = 0;
    for handle in handles {
        match handle.join() {
            Ok((Ok(200), latencia)) => {
                sucesso += 1;
                latencias.push(latencia);
            }
            Ok((_, latencia)) => {
                erros += 1;
                latencias.push(latencia);
            }
            Err(_) => erros += 1,
        }
    }
    Ok(RelatorioCarga::novo(
        perfil.conexoes,
        sucesso,
        erros,
        latencias,
    ))
}

fn requisitar(alvo: Alvo, timeout: Duration) -> Result<u16, String> {
    let mut stream =
        TcpStream::connect_timeout(&alvo.endereco, timeout).map_err(|e| format!("conexão: {e}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| format!("timeout: {e}"))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| format!("timeout: {e}"))?;
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .map_err(|e| format!("escrita: {e}"))?;
    let mut resposta = String::new();
    stream
        .read_to_string(&mut resposta)
        .map_err(|e| format!("leitura: {e}"))?;
    resposta
        .lines()
        .next()
        .and_then(|linha| linha.split_whitespace().nth(1))
        .ok_or_else(|| "status ausente".to_string())?
        .parse::<u16>()
        .map_err(|_| "status inválido".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn servidor() -> (Alvo, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming().take(8) {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
                );
            }
        });
        (Alvo { endereco }, handle)
    }

    #[test]
    fn carga_mede_sucesso_e_percentil() {
        let (alvo, servidor) = servidor();
        let relatorio = executar(
            alvo,
            PerfilCarga {
                conexoes: 8,
                ..PerfilCarga::referencia()
            },
        )
        .unwrap();
        assert_eq!(relatorio.conexoes, 8);
        assert_eq!(relatorio.sucesso, 8);
        assert_eq!(relatorio.erros, 0);
        assert!(relatorio.p95_ms >= relatorio.p50_ms);
        servidor.join().unwrap();
    }

    #[test]
    fn alvo_fechado_conta_erro_sem_travar() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        drop(listener);
        let relatorio = executar(
            Alvo { endereco },
            PerfilCarga {
                conexoes: 2,
                timeout_ms: 100,
                ..PerfilCarga::referencia()
            },
        )
        .unwrap();
        assert_eq!(relatorio.erros, 2);
        assert_eq!(relatorio.sucesso, 0);
    }
}
