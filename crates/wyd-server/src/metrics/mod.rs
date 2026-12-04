//! `GET /metrics` no formato Prometheus 0.0.4.
//!
//! Os nomes publicados aqui são os do processo que já existe nesta árvore:
//! `wyd_server_uptime_seconds`, `wyd_server_channels_published` e os contadores
//! `wyd_status_requests_total`/`wyd_status_health_failures_total`. Eles são
//! contados de verdade; não há gauge zerado fingindo medição de motor que ainda
//! não existe. A stack de `wyd-ops/scripts/monitoring/` consome exatamente estes nomes.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Contadores e gauges do processo de jogo.
#[derive(Debug)]
pub struct ServiceMetrics {
    started: Instant,
    channels: u64,
    status_requests: AtomicU64,
    health_failures: AtomicU64,
    net: wyd_net::observability::Metricas,
}

impl ServiceMetrics {
    /// Cria o registro com o número de canais publicados.
    #[must_use]
    pub fn new(channels: usize) -> Self {
        Self {
            started: Instant::now(),
            channels: channels as u64,
            status_requests: AtomicU64::new(0),
            health_failures: AtomicU64::new(0),
            net: wyd_net::observability::Metricas::novas(),
        }
    }

    /// Métricas do transporte, publicadas no mesmo `/metrics`.
    #[must_use]
    pub fn net(&self) -> &wyd_net::observability::Metricas {
        &self.net
    }

    /// Conta uma leitura de `serv00.htm`.
    pub fn status_served(&self) {
        self.status_requests.fetch_add(1, Ordering::Relaxed);
    }

    /// Conta uma sonda `/health` que falhou.
    pub fn health_checked(&self, healthy: bool) {
        if !healthy {
            self.health_failures.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Texto Prometheus do processo.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# HELP wyd_server_uptime_seconds Segundos desde o start do servidor de jogo.\n",
        );
        out.push_str("# TYPE wyd_server_uptime_seconds gauge\n");
        out.push_str(&format!(
            "wyd_server_uptime_seconds {}\n",
            self.started.elapsed().as_secs()
        ));
        out.push_str(
            "# HELP wyd_server_channels_published Canais de jogo publicados no serv00.htm.\n",
        );
        out.push_str("# TYPE wyd_server_channels_published gauge\n");
        out.push_str(&format!(
            "wyd_server_channels_published {}\n",
            self.channels
        ));
        out.push_str("# HELP wyd_status_requests_total Leituras de serv00.htm atendidas.\n");
        out.push_str("# TYPE wyd_status_requests_total counter\n");
        out.push_str(&format!(
            "wyd_status_requests_total {}\n",
            self.status_requests.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP wyd_status_health_failures_total Checks de /health que falharam.\n");
        out.push_str("# TYPE wyd_status_health_failures_total counter\n");
        out.push_str(&format!(
            "wyd_status_health_failures_total {}\n",
            self.health_failures.load(Ordering::Relaxed)
        ));
        out.push_str(&self.net.render());
        out
    }
}

fn atender(mut conexao: TcpStream, metrics: &ServiceMetrics) -> std::io::Result<()> {
    let _ = conexao.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = conexao.set_write_timeout(Some(Duration::from_secs(10)));
    let mut leitor = BufReader::new(&conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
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

/// Escuta `endereco` e serve `/metrics` até o processo terminar.
pub fn serve(endereco: &str, metrics: Arc<ServiceMetrics>) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    serve_listener(listener, metrics)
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

    #[test]
    fn metricas_do_processo_aparecem_no_texto() {
        let metrics = ServiceMetrics::new(2);
        metrics.status_served();
        metrics.health_checked(false);
        let texto = metrics.render();
        assert!(texto.contains("wyd_server_channels_published 2"));
        assert!(texto.contains("wyd_status_requests_total 1"));
        assert!(texto.contains("wyd_status_health_failures_total 1"));
        assert!(texto.contains("# TYPE wyd_server_uptime_seconds gauge"));
        assert!(texto.contains("wyd_server_uptime_seconds 0"));
        assert!(texto.contains("wyd_net_connections_open"));
        assert!(texto.contains("wyd_net_malformed_frames_total"));
    }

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
        std::io::Read::read_to_string(&mut conexao, &mut resposta).expect("corpo");
        resposta
    }
}
