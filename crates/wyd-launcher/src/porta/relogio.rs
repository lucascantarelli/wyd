//! Porta de relógio monotônico para medir tempo sem `sleep` em teste.

use std::time::Instant;

/// Relógio monotônico injetável.
pub trait Relogio: Send + Sync {
    /// Instante atual do relógio.
    fn agora(&self) -> Instant;
}
