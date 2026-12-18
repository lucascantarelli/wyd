//! Dinheiro em unidades menores inteiras (`P-07`, `S3`).
//!
//! O `wyd-sim` calcula só `gold`; o valor é sempre inteiro em unidades menores, sem `f64`
//! e sem escala global (`LSIM-04`). A fórmula de economia mora em [`crate::dominio::economia`].

/// Quantia de `gold` em unidades menores inteiras.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Dinheiro(u64);

impl Dinheiro {
    /// Zero unidades menores.
    pub const ZERO: Self = Self(0);

    /// Constrói a partir do inteiro em unidades menores.
    #[must_use]
    pub const fn new(unidades: u64) -> Self {
        Self(unidades)
    }

    /// Valor cru em unidades menores.
    #[must_use]
    pub const fn unidades(self) -> u64 {
        self.0
    }
}
