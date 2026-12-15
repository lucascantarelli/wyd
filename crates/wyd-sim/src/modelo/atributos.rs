//! Basis points e faixa percentual (`LSIM-04`, `S2`).
//!
//! Percentual vive em basis points (`10_000` = 100%); o modelo só guarda o valor e
//! converte a faixa. A aplicação com aritmética inteira mora em
//! [`crate::dominio::aritmetica`].

/// Basis point: `10_000` = 100%.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Bps(u32);

impl Bps {
    /// Zero por cento.
    pub const ZERO: Self = Self(0);
    /// Cem por cento.
    pub const FULL: Self = Self(10_000);

    /// Valor cru.
    #[must_use]
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    /// Converte pontos percentuais (`150` = 150%).
    #[must_use]
    pub const fn from_percent(points: u32) -> Self {
        Self(points.saturating_mul(100))
    }

    /// Valor cru em basis points.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Limita à faixa fechada.
    #[must_use]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(self.0.clamp(min.0, max.0))
    }
}
