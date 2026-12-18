//! Aritmética inteira compartilhada pelas fórmulas (`LSIM-04`, `S2`).
//!
//! Percentual vive em basis points (`10_000` = 100%); dinheiro e vida ficam em inteiro.
//! O arredondamento é meio-para-longe-do-zero, aplicado **uma vez** por fórmula, e a
//! divisão inteira verifica o divisor antes de dividir. `f64` não entra no estado.

use crate::modelo::atributos::Bps;

impl Bps {
    /// Aplica o percentual com truncamento.
    #[must_use]
    pub fn apply(self, value: u32) -> u32 {
        mul_bps(value, self.raw())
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
    div_round_u128(u128::from(numerador), u128::from(denominador))
        .map(|valor| u64::try_from(valor).unwrap_or(u64::MAX))
}

/// Divide em `u128` com arredondamento meio-para-longe-do-zero, sem `f64`.
///
/// Usado pelas fórmulas que multiplicam entradas antes de dividir (`economia` e `movimento`).
/// O divisor zero devolve `None`.
#[must_use]
pub fn div_round_u128(numerador: u128, denominador: u128) -> Option<u128> {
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
