//! Drop do 7662 — **divisor**, não peso (`docs/wyd/sistemas/drops.md` §1).
//!
//! Fonte: `deprecated/docs/wyd/sistemas/drops.md` §1, itens 3–4 (confirmado em
//! `TMSrv/MobKilled.cpp:2759-2887` + `Basedef.cpp:222-239`): a taxa base do slot é
//! `g_pDropRate[slot]`, um **divisor**; o item cai quando `rand() % rate == 0`. `rate = 1`
//! cai sempre e `rate = 0` também cai (o legado trata o divisor nulo como queda garantida,
//! sem dividir por zero).
//!
//! **O que este módulo não faz:** não sorteia (o roll vem do gerador do `wyd-core`, e a
//! paridade byte a byte do `rand()` é `G-20`), não escala a taxa pelo nível do monstro
//! (`drops.md` §1, item 6, sem fórmula publicada) e não aplica o bônus de gema/canal
//! (`drops.md` §2 e §"Gema de diamante", sem fórmula decidida). O divisor vem do conteúdo.

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Valor-base que a fórmula usa: o divisor do slot em `g_pDropRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotDivisor(u32);

impl SlotDivisor {
    /// Divisor do slot; `0` e `1` são queda garantida, como no legado.
    #[must_use]
    pub const fn new(divisor: u32) -> Self {
        Self(divisor)
    }

    /// Divisor cru.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// O item cai, dado o divisor do slot e o inteiro gerado?
///
/// `roll % divisor == 0` — a regra do 7662. Divisor `0` ou `1` cai sempre, sem divisão por
/// zero: o legado já trata `rate = 0` como queda garantida (`drops.md` §1, item 4).
#[must_use]
pub fn drops(divisor: SlotDivisor, roll: u32) -> bool {
    divisor.raw() <= 1 || roll.is_multiple_of(divisor.raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisor_um_e_zero_caem_sempre() {
        assert!(drops(SlotDivisor::new(1), 0));
        assert!(drops(SlotDivisor::new(1), 12_345));
        assert!(drops(SlotDivisor::new(0), 7));
    }

    #[test]
    fn a_regra_e_resto_zero_do_divisor() {
        // 900 (slot 0–7): cai em 0, 900 e 1.800; não cai em 1 nem em 901.
        assert!(drops(SlotDivisor::new(900), 0));
        assert!(drops(SlotDivisor::new(900), 900));
        assert!(drops(SlotDivisor::new(900), 1_800));
        assert!(!drops(SlotDivisor::new(900), 1));
        assert!(!drops(SlotDivisor::new(900), 901));
        // 4 (slots 8–10): cai em todo múltiplo de 4.
        assert!(drops(SlotDivisor::new(4), 8));
        assert!(!drops(SlotDivisor::new(4), 9));
    }

    #[test]
    fn divisor_grande_reduz_a_chance_sem_mudar_a_regra() {
        assert!(drops(SlotDivisor::new(20_000), 20_000));
        assert!(!drops(SlotDivisor::new(20_000), 20_001));
    }
}
