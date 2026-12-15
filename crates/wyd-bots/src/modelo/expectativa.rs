//! Expectativa de um passo de cenário (`B2`).

/// O que um passo espera do servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expectativa {
    /// Status HTTP esperado.
    pub status: u16,
}

impl Expectativa {
    /// Cria a expectativa de status.
    #[must_use]
    pub const fn status(status: u16) -> Self {
        Self { status }
    }
}
