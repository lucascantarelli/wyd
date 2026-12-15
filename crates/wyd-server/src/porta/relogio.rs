//! Porta de tempo para cálculo de uptime e medições do processo.

use std::fmt;
use std::time::Instant;

/// Relógio injetável da aplicação.
pub trait Relogio: Send + Sync + fmt::Debug {
    /// Instante atual do relógio.
    fn agora(&self) -> Instant;
}
