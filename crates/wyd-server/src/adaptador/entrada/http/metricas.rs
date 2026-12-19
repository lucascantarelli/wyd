//! Entrada HTTP de `GET /metrics` no formato Prometheus 0.0.4.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use crate::infra::metricas::ServiceMetrics;

fn ler_linha_limitada<R: BufRead>(leitor: &mut R, limite: usize) -> std::io::Result<String> {
    let mut linha = String::new();
    let mut limitado = (&mut *leitor).take(limite as u64);
    limitado.read_line(&mut linha)?;
    Ok(linha)
}

fn atender(mut conexao: TcpStream, metrics: &ServiceMetrics) -> std::io::Result<()> {
    let _ = conexao.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = conexao.set_write_timeout(Some(Duration::from_secs(10)));
    let mut leitor = BufReader::new(&conexao);
    let linha = ler_linha_limitada(&mut leitor, super::MAX_CABECALHO)?;
    let caminho = linha.split_whitespace().nth(1).unwrap_or("");
    let (status, tipo, corpo) = if caminho == "/metrics" {
        (
            200,
            "text/plain; version=0.0.4; charset=utf-8",
            metrics.render(),
        )
    } else {
        (
            404,
            "text/plain; charset=utf-8",
            String::from("nao encontrado\n"),
        )
    };
    let resposta = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        if status == 200 { "OK" } else { "Not Found" },
        corpo.len()
    );
    conexao.write_all(resposta.as_bytes())?;
    conexao.flush()
}

/// Serve um listener já aberto (usado pelo teste HTTP e pelo binário).
pub fn serve_listener(listener: TcpListener, metrics: Arc<ServiceMetrics>) -> std::io::Result<()> {
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                let metrics = Arc::clone(&metrics);
                std::thread::spawn(move || {
                    let _ = atender(conexao, &metrics);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Read;

    #[test]
    fn http_serve_metrics_e_recusa_outra_rota() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
        let endereco = listener.local_addr().expect("endereco");
        let metrics = Arc::new(ServiceMetrics::new(0));
        std::thread::spawn(move || {
            let _ = serve_listener(listener, metrics);
        });

        let resposta = requisitar(endereco, "/metrics");
        assert!(resposta.starts_with("HTTP/1.1 200 OK"));
        assert!(resposta.contains("wyd_server_uptime_seconds"));
        assert!(resposta.contains("Content-Type: text/plain; version=0.0.4"));

        let resposta = requisitar(endereco, "/outra");
        assert!(resposta.starts_with("HTTP/1.1 404 Not Found"));
    }

    #[test]
    fn leitura_de_linha_respeita_o_teto_de_cabecalho() {
        let entrada = vec![b'a'; 20 * 1024];
        let limite = super::super::MAX_CABECALHO;
        let linha = super::ler_linha_limitada(&mut &entrada[..], limite).expect("lê limitado");
        assert_eq!(linha.len(), limite);
    }

    fn requisitar(endereco: std::net::SocketAddr, rota: &str) -> String {
        let mut conexao = TcpStream::connect(endereco).expect("conecta");
        conexao
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        conexao
            .write_all(
                format!("GET {rota} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                    .as_bytes(),
            )
            .expect("GET");
        let mut resposta = String::new();
        conexao.read_to_string(&mut resposta).expect("corpo");
        resposta
    }
}
