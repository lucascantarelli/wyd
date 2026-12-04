//! Métricas de conexão, bytes, erros e recusas (`RF-NET-007`).
//!
//! O render é Prometheus 0.0.4 e não inclui payload, endereço de jogador nem DSN. O
//! servidor publica o texto no seu `/metrics`; a contagem é feita no ponto do evento.

use std::sync::atomic::{AtomicU64, Ordering};

/// Contadores do transporte.
#[derive(Debug, Default)]
pub struct Metricas {
    conexoes_abertas: AtomicU64,
    bytes_c2s: AtomicU64,
    bytes_s2c: AtomicU64,
    erros: AtomicU64,
    timeouts: AtomicU64,
    recusas: AtomicU64,
    malformados: AtomicU64,
}

impl Metricas {
    /// Registro zerado.
    #[must_use]
    pub fn novas() -> Self {
        Self::default()
    }

    /// Uma conexão aceita.
    pub fn conexao_aberta(&self) {
        self.conexoes_abertas.fetch_add(1, Ordering::Relaxed);
    }

    /// Uma conexão encerrada.
    pub fn conexao_fechada(&self) {
        self.conexoes_abertas.fetch_sub(1, Ordering::Relaxed);
    }

    /// Bytes no sentido cliente→servidor.
    pub fn bytes_entrada(&self, bytes: u64) {
        self.bytes_c2s.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Bytes no sentido servidor→cliente.
    pub fn bytes_saida(&self, bytes: u64) {
        self.bytes_s2c.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Erro classificado.
    pub fn erro(&self) {
        self.erros.fetch_add(1, Ordering::Relaxed);
    }

    /// Timeout de leitura ou escrita.
    pub fn timeout(&self) {
        self.timeouts.fetch_add(1, Ordering::Relaxed);
    }

    /// Recusa por limite.
    pub fn recusa(&self) {
        self.recusas.fetch_add(1, Ordering::Relaxed);
    }

    /// Quadro malformado descartado.
    pub fn malformado(&self) {
        self.malformados.fetch_add(1, Ordering::Relaxed);
    }

    /// Texto Prometheus.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (nome, tipo, ajuda, valor) in [
            (
                "wyd_net_connections_open",
                "gauge",
                "Conexões abertas no transporte.",
                self.conexoes_abertas.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_bytes_in_total",
                "counter",
                "Bytes recebidos do cliente.",
                self.bytes_c2s.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_bytes_out_total",
                "counter",
                "Bytes enviados ao cliente.",
                self.bytes_s2c.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_errors_total",
                "counter",
                "Erros classificados do transporte.",
                self.erros.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_timeouts_total",
                "counter",
                "Operações que excederam o prazo.",
                self.timeouts.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_rejections_total",
                "counter",
                "Recusas por limite ou política.",
                self.recusas.load(Ordering::Relaxed),
            ),
            (
                "wyd_net_malformed_frames_total",
                "counter",
                "Quadros malformados descartados sem payload.",
                self.malformados.load(Ordering::Relaxed),
            ),
        ] {
            out.push_str(&format!(
                "# HELP {nome} {ajuda}\n# TYPE {nome} {tipo}\n{nome} {valor}\n"
            ));
        }
        out
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contadores_aparecem_no_render() {
        let metricas = Metricas::novas();
        metricas.conexao_aberta();
        metricas.bytes_entrada(10);
        metricas.bytes_saida(20);
        metricas.erro();
        metricas.timeout();
        metricas.recusa();
        metricas.malformado();
        metricas.conexao_fechada();
        let texto = metricas.render();
        assert!(texto.contains("wyd_net_connections_open 0"));
        assert!(texto.contains("wyd_net_bytes_in_total 10"));
        assert!(texto.contains("wyd_net_bytes_out_total 20"));
        assert!(texto.contains("wyd_net_errors_total 1"));
        assert!(texto.contains("wyd_net_timeouts_total 1"));
        assert!(texto.contains("wyd_net_rejections_total 1"));
        assert!(texto.contains("wyd_net_malformed_frames_total 1"));
        assert!(!texto.contains("corpo="));
    }
}
