//! Regeneração sem perder fração entre ticks (`S2`).
//!
//! Fonte: `deprecated/crates/wyd-sim/src/formula/regen.rs`. A taxa-base não é
//! publicada; ela é entrada. O acumulador carrega o resto para que 20 ticks de
//! `2.000/s` a 20 Hz entreguem exatamente `2.000`, nunca `1.900`.

/// Resto inteiro carregado entre ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RegenAccumulator {
    carry: u32,
}

impl RegenAccumulator {
    /// Resto acumulado, visível para auditoria.
    #[must_use]
    pub const fn carry(self) -> u32 {
        self.carry
    }
}

/// Quantidade a aplicar neste tick.
pub fn per_tick(
    rate_per_second: u32,
    tick_hz: u32,
    accumulator: &mut RegenAccumulator,
) -> Result<u32, &'static str> {
    if tick_hz == 0 {
        return Err("cadência de tick não pode ser zero");
    }
    let total = accumulator.carry.saturating_add(rate_per_second);
    accumulator.carry = total % tick_hz;
    Ok(total / tick_hz)
}

/// Soma regeneração respeitando o teto.
#[must_use]
pub fn apply_to(current: u32, max: u32, amount: u32) -> u32 {
    current.saturating_add(amount).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn um_segundo_entrega_a_taxa_inteira() {
        let mut acc = RegenAccumulator::default();
        let total: u32 = (0..20)
            .map(|_| per_tick(2_000, 20, &mut acc).expect("cadência válida"))
            .sum();
        assert_eq!(total, 2_000);
        assert_eq!(acc.carry(), 0);
    }

    #[test]
    fn taxa_indivisivel_carrega_o_resto() {
        let mut acc = RegenAccumulator::default();
        let total: u32 = (0..20)
            .map(|_| per_tick(7, 20, &mut acc).expect("cadência válida"))
            .sum();
        assert_eq!(total, 7);
    }

    #[test]
    fn zero_hz_e_erro_e_teto_satura() {
        let mut acc = RegenAccumulator::default();
        assert!(per_tick(10, 0, &mut acc).is_err());
        assert_eq!(apply_to(90, 100, 50), 100);
    }
}
