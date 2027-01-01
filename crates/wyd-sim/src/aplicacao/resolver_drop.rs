//! Caso de uso de drop (`S3`).
//!
//! Ordem documentada: o conteúdo/bônus entrega o divisor efetivo do slot (`LSIM-10`, ver
//! [`crate::dominio::drop::divisor_efetivo`]) e a fórmula de [`crate::dominio::drop`] decide a
//! queda para o `roll` gerado pelo `wyd-core` (`G-20`). Este caso de uso não sorteia nem escala
//! a taxa.

use crate::dominio::drop::drops;
use crate::modelo::item::SlotDivisor;

/// Decide se o item de um slot cai, dado o divisor efetivo do conteúdo e o roll do core.
#[must_use]
pub fn resolver_drop(divisor: SlotDivisor, roll: u32) -> bool {
    drops(divisor, roll)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisor_do_conteudo_e_roll_decidem_a_queda() {
        assert!(resolver_drop(SlotDivisor::new(900), 900));
        assert!(!resolver_drop(SlotDivisor::new(900), 901));
        assert!(resolver_drop(SlotDivisor::new(0), 7));
        assert!(resolver_drop(SlotDivisor::new(1), 12_345));
    }
}
