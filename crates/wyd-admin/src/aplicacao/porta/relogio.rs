//! Porta de tempo: instante de referência para `_at` e para o prazo da ação.

/// Relógio da aplicação.
pub trait Relogio: Send + Sync {
    /// Instante atual em RFC 3339, UTC.
    fn agora(&self) -> String;
}
