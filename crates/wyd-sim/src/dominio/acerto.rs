//! Acerto e crítico (`deprecated/crates/wyd-sim/src/formula/hit.rs`, `S2`).
//!
//! Separado de [`crate::dominio::dano`]: este módulo só decide se o golpe acerta. A
//! chance é `100% + acurácia − evasão`, limitada a `0..=100%`; o roll é metade aberta em
//! cima (`0..10_000`), então `10_000` sempre acerta e `0` nunca acerta.

use crate::modelo::atributos::Bps;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Escala da chance em basis points.
pub const HIT_SCALE: u32 = 10_000;

/// Chance de acerto em bps.
#[must_use]
pub fn hit_chance_bps(accuracy: Bps, evasion: Bps) -> Bps {
    let bruto = i64::from(HIT_SCALE) + i64::from(accuracy.raw()) - i64::from(evasion.raw());
    Bps::new(u32::try_from(bruto.clamp(0, i64::from(HIT_SCALE))).unwrap_or(0))
}

/// O golpe acerta?
#[must_use]
pub fn hits(roll: u32, chance: Bps) -> bool {
    roll < chance.raw()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limites_sao_fechados_em_cima() {
        assert!(hits(9_999, Bps::FULL));
        assert!(!hits(0, Bps::ZERO));
    }

    #[test]
    fn evasao_alta_satura_em_zero() {
        assert_eq!(hit_chance_bps(Bps::ZERO, Bps::from_percent(150)), Bps::ZERO);
        assert_eq!(
            hit_chance_bps(Bps::from_percent(20), Bps::from_percent(70)).raw(),
            5_000
        );
    }
}
