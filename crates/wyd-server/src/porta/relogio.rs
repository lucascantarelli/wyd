//! Porta de tempo para cálculo de uptime e medições do processo.

use std::fmt;
use std::time::Instant;

/// Relógio injetável da aplicação.
pub trait Relogio: Send + Sync + fmt::Debug {
    /// Instante atual do relógio.
    fn agora(&self) -> Instant;
}

/// Relógio de parede em segundos Unix (validade da troca de canal).
pub trait RelogioDeParede: Send + Sync {
    /// Segundos desde 1970-01-01 UTC.
    fn agora_segundos(&self) -> i64;

    /// Milissegundos desde 1970-01-01 UTC (janela de atraso de poção).
    fn agora_milissegundos(&self) -> u64 {
        u64::try_from(self.agora_segundos())
            .unwrap_or(0)
            .saturating_mul(1000)
    }
}
