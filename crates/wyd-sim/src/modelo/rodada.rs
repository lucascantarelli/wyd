//! Resultado de um round do cenário (`S2`).

/// Resultado de um round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Round {
    /// Acertou?
    pub acertou: bool,
    /// Dano aplicado.
    pub dano: u32,
    /// Vida restante.
    pub vida: u32,
}
