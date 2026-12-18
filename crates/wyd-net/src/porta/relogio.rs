//! Porta de relógio monotônico em milissegundos (`N3`).

/// Relógio injetável; o domínio e a aplicação não leem o relógio do sistema.
pub trait Relogio: Send + Sync + std::fmt::Debug {
    /// Milissegundos monotônicos desde a origem do relógio.
    fn agora_ms(&self) -> u64;
}
