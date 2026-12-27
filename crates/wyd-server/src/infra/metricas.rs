//! Contadores e gauges do processo, com relógio injetável.
//!
//! Os nomes publicados são os do processo que já existe: `wyd_server_uptime_seconds`,
//! `wyd_server_channels_published`, `wyd_status_requests_total` e
//! `wyd_status_health_failures_total`. A stack de `wyd-ops/scripts/monitoring/` consome
//! exatamente estes nomes.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::metricas_operacoes::MetricasDeOperacoes;
use crate::porta::metricas::Metricas;
use crate::porta::relogio::Relogio;

/// Relógio de parede do processo.
#[derive(Debug, Clone, Copy, Default)]
pub struct RelogioSistema;

impl RelogioSistema {
    /// Relógio do sistema operacional.
    #[must_use]
    pub fn novo() -> Self {
        Self
    }
}

impl Relogio for RelogioSistema {
    fn agora(&self) -> Instant {
        Instant::now()
    }
}

/// Contadores e gauges do processo de jogo.
#[derive(Debug)]
pub struct ServiceMetrics {
    relogio: Arc<dyn Relogio>,
    started: Instant,
    channels: u64,
    status_requests: AtomicU64,
    health_failures: AtomicU64,
    operacoes: Arc<MetricasDeOperacoes>,
    net: Arc<wyd_net::observability::Metricas>,
}

impl ServiceMetrics {
    /// Cria o registro com o número de canais publicados.
    #[must_use]
    pub fn new(channels: usize) -> Self {
        Self::com_relogio(channels, Arc::new(RelogioSistema::novo()))
    }

    /// Cria o registro com relógio injetado (usado em teste determinístico).
    #[must_use]
    pub fn com_relogio(channels: usize, relogio: Arc<dyn Relogio>) -> Self {
        let started = relogio.agora();
        Self {
            relogio,
            started,
            channels: channels as u64,
            status_requests: AtomicU64::new(0),
            health_failures: AtomicU64::new(0),
            operacoes: Arc::new(MetricasDeOperacoes::default()),
            net: Arc::new(wyd_net::observability::Metricas::novas()),
        }
    }

    /// Métricas de rede compartilhadas com o listener CPSock.
    #[must_use]
    pub fn rede(&self) -> Arc<wyd_net::observability::Metricas> {
        Arc::clone(&self.net)
    }

    /// Contadores de conflito, resync e retentativa compartilhados com o CPSock.
    #[must_use]
    pub fn operacoes(&self) -> Arc<MetricasDeOperacoes> {
        Arc::clone(&self.operacoes)
    }

    /// Texto Prometheus do processo.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# HELP wyd_server_uptime_seconds Segundos desde o start do servidor de jogo.\n",
        );
        out.push_str("# TYPE wyd_server_uptime_seconds gauge\n");
        let decorrido = self.relogio.agora().saturating_duration_since(self.started);
        out.push_str(&format!(
            "wyd_server_uptime_seconds {}\n",
            decorrido.as_secs()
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
        self.operacoes.render(&mut out);
        out.push_str(&self.net.render());
        out
    }
}

impl Metricas for ServiceMetrics {
    fn registrar_status_servido(&self) {
        self.status_requests.fetch_add(1, Ordering::Relaxed);
    }

    fn registrar_health_verificado(&self, saudavel: bool) {
        if !saudavel {
            self.health_failures.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;
    use std::time::Duration;

    #[derive(Debug)]
    struct RelogioFalso {
        atual: Mutex<Instant>,
    }

    impl RelogioFalso {
        fn novo(inicio: Instant) -> Self {
            Self {
                atual: Mutex::new(inicio),
            }
        }

        fn avancar(&self, segundos: u64) {
            if let Ok(mut atual) = self.atual.lock() {
                *atual += Duration::from_secs(segundos);
            }
        }
    }

    impl Relogio for RelogioFalso {
        fn agora(&self) -> Instant {
            *self.atual.lock().unwrap_or_else(|erro| erro.into_inner())
        }
    }

    #[test]
    fn uptime_usa_relogio_injetado() {
        let base = Instant::now();
        let relogio = Arc::new(RelogioFalso::novo(base));
        let metricas = ServiceMetrics::com_relogio(1, relogio.clone());
        relogio.avancar(5);
        assert!(metricas.render().contains("wyd_server_uptime_seconds 5"));
    }

    #[test]
    fn metricas_do_processo_aparecem_no_texto() {
        let metrics = ServiceMetrics::new(2);
        Metricas::registrar_status_servido(&metrics);
        Metricas::registrar_health_verificado(&metrics, false);
        let texto = metrics.render();
        assert!(texto.contains("wyd_server_channels_published 2"));
        assert!(texto.contains("wyd_status_requests_total 1"));
        assert!(texto.contains("wyd_status_health_failures_total 1"));
        assert!(texto.contains("# TYPE wyd_server_uptime_seconds gauge"));
        assert!(texto.contains("wyd_server_uptime_seconds 0"));
        assert!(texto.contains("wyd_net_connections_open"));
        assert!(texto.contains("wyd_net_malformed_frames_total"));
        assert!(texto.contains("wyd_server_cas_conflicts_total{operacao=\"moeda\"} 0"));
        assert!(texto.contains("wyd_server_cas_resync_failures_total{operacao=\"venda\"} 0"));
        assert!(texto.contains("wyd_server_cas_retries_total{operacao=\"item\"} 0"));
    }
}
