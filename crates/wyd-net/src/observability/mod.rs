//! Métricas de conexão, bytes, erros e recusas (`RF-NET-007`).
//!
//! O render é Prometheus 0.0.4 e não inclui payload, endereço de jogador nem DSN. O
//! servidor publica o texto no seu `/metrics`; a contagem é feita no ponto do evento.
//! Desde a `N3` cada recusa também é contada pelo motivo estável (`Q-NET-1 = A`).

use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::MotivoDeRecusa;
use crate::porta::metricas::Metricas as PortaMetricas;

const MOTIVOS: [MotivoDeRecusa; 5] = [
    MotivoDeRecusa::RateLimited,
    MotivoDeRecusa::TooManyPerIp,
    MotivoDeRecusa::TooManyTotal,
    MotivoDeRecusa::TimeoutHandshake,
    MotivoDeRecusa::TimeoutIdle,
];

fn indice_do_motivo(motivo: MotivoDeRecusa) -> usize {
    match motivo {
        MotivoDeRecusa::RateLimited => 0,
        MotivoDeRecusa::TooManyPerIp => 1,
        MotivoDeRecusa::TooManyTotal => 2,
        MotivoDeRecusa::TimeoutHandshake => 3,
        MotivoDeRecusa::TimeoutIdle => 4,
    }
}

/// Contadores do transporte.
#[derive(Debug)]
pub struct Metricas {
    conexoes_abertas: AtomicU64,
    bytes_c2s: AtomicU64,
    bytes_s2c: AtomicU64,
    erros: AtomicU64,
    timeouts: AtomicU64,
    recusas: AtomicU64,
    recusas_por_motivo: [AtomicU64; 5],
    malformados: AtomicU64,
}

impl Default for Metricas {
    fn default() -> Self {
        Self {
            conexoes_abertas: AtomicU64::new(0),
            bytes_c2s: AtomicU64::new(0),
            bytes_s2c: AtomicU64::new(0),
            erros: AtomicU64::new(0),
            timeouts: AtomicU64::new(0),
            recusas: AtomicU64::new(0),
            recusas_por_motivo: std::array::from_fn(|_| AtomicU64::new(0)),
            malformados: AtomicU64::new(0),
        }
    }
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

    /// Recusa por limite com motivo estável.
    pub fn recusa(&self, motivo: MotivoDeRecusa) {
        self.recusas.fetch_add(1, Ordering::Relaxed);
        self.recusas_por_motivo[indice_do_motivo(motivo)].fetch_add(1, Ordering::Relaxed);
    }

    /// Recusas acumuladas de um motivo.
    #[must_use]
    pub fn recusas_por_motivo(&self, motivo: MotivoDeRecusa) -> u64 {
        self.recusas_por_motivo[indice_do_motivo(motivo)].load(Ordering::Relaxed)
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
        out.push_str("# HELP wyd_net_rejections_by_reason_total Recusas por motivo estável.\n");
        out.push_str("# TYPE wyd_net_rejections_by_reason_total counter\n");
        for motivo in MOTIVOS {
            out.push_str(&format!(
                "wyd_net_rejections_by_reason_total{{reason=\"{}\"}} {}\n",
                motivo.como_str(),
                self.recusas_por_motivo(motivo)
            ));
        }
        out
    }
}

impl PortaMetricas for Metricas {
    fn conexao_aberta(&self) {
        Metricas::conexao_aberta(self);
    }

    fn conexao_fechada(&self) {
        Metricas::conexao_fechada(self);
    }

    fn bytes_entrada(&self, bytes: u64) {
        Metricas::bytes_entrada(self, bytes);
    }

    fn bytes_saida(&self, bytes: u64) {
        Metricas::bytes_saida(self, bytes);
    }

    fn erro(&self) {
        Metricas::erro(self);
    }

    fn timeout(&self) {
        Metricas::timeout(self);
    }

    fn recusa(&self, motivo: MotivoDeRecusa) {
        Metricas::recusa(self, motivo);
    }

    fn malformado(&self) {
        Metricas::malformado(self);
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
        metricas.recusa(MotivoDeRecusa::TooManyPerIp);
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
        assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"TooManyPerIp\"} 1"));
        assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"RateLimited\"} 0"));
        assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 1);
        assert!(!texto.contains("corpo="));
    }
}
