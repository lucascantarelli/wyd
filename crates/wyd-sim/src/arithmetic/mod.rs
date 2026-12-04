//! Aritmética inteira compartilhada pelas fórmulas (`LSIM-04`).
//!
//! Percentual vive em basis points (`10_000` = 100%); dinheiro e vida ficam em inteiro.
//! O arredondamento é meio-para-longe-do-zero, aplicado **uma vez** por fórmula, e a
//! divisão inteira verifica o divisor antes de dividir. `f64` não entra no estado.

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

    /// Aplica o percentual com truncamento.
    #[must_use]
    pub fn apply(self, value: u32) -> u32 {
        mul_bps(value, self.0)
    }
}

/// Multiplica por basis points, truncando e saturando em `u32::MAX`.
#[must_use]
pub fn mul_bps(value: u32, bps: u32) -> u32 {
    let produto = u64::from(value) * u64::from(bps);
    let saida = produto / 10_000;
    u32::try_from(saida).unwrap_or(u32::MAX)
}

/// Divide com arredondamento meio-para-longe-do-zero, sem `f64`.
///
/// O divisor zero é erro de chamada; `None` evita um pânico no meio do tick.
#[must_use]
pub fn div_round(numerador: u64, denominador: u64) -> Option<u64> {
    if denominador == 0 {
        return None;
    }
    let quociente = numerador / denominador;
    let resto = numerador % denominador;
    if resto.saturating_mul(2) >= denominador {
        Some(quociente.saturating_add(1))
    } else {
        Some(quociente)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentual_trunca_e_satura() {
        assert_eq!(Bps::from_percent(150).apply(100), 150);
        assert_eq!(Bps::from_percent(33).apply(10), 3);
        assert_eq!(mul_bps(u32::MAX, 20_000), u32::MAX);
    }

    #[test]
    fn arredonda_meio_para_longe_do_zero() {
        assert_eq!(div_round(5, 2), Some(3));
        assert_eq!(div_round(3, 2), Some(2));
        assert_eq!(div_round(1, 3), Some(0));
        assert_eq!(div_round(2, 3), Some(1));
        assert_eq!(div_round(7, 0), None);
    }
}
