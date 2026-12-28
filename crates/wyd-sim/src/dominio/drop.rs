//! Drop do 7662 — **divisor**, não peso (`docs/wyd/sistemas/drops.md` §1, `S2`).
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

use crate::modelo::item::SlotDivisor;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Quantidade de slots de `Carry[64]` do template de mob.
pub const SLOTS_DE_CARRY: usize = 64;

/// Divisor base de drop por slot (`g_pDropRate` do 7662, `Basedef.cpp:222-239`).
///
/// Os slots 8..=11 formam o grupo especial do legado: 8..=10 usam 4 e o slot 11
/// é o fallback garantido (divisor 1), com no máximo um item do grupo por abate
/// (`drops.md` §1). O sorteio e a montagem da mochila ficam no servidor.
#[must_use]
pub fn divisor_base(slot: u8) -> SlotDivisor {
    let raw = match slot {
        0..=7 => 900,
        8..=10 => 4,
        11 => 1,
        12..=15 => 900,
        16..=23 => 20_000,
        24..=47 => 2_000,
        48..=55 => 3_000,
        56 => 1,
        57 => 35,
        58 => 500,
        59 => 2_500,
        60..=61 => 5_000,
        62 => 10_000,
        63 => 20_000,
        _ => 1,
    };
    SlotDivisor::new(raw)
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

    #[test]
    fn tabela_base_cobre_os_slots_do_grupo_e_os_demais() {
        assert_eq!(divisor_base(0).raw(), 900);
        assert_eq!(divisor_base(7).raw(), 900);
        assert_eq!(divisor_base(8).raw(), 4);
        assert_eq!(divisor_base(10).raw(), 4);
        assert_eq!(divisor_base(11).raw(), 1);
        assert_eq!(divisor_base(16).raw(), 20_000);
        assert_eq!(divisor_base(56).raw(), 1);
        assert_eq!(divisor_base(63).raw(), 20_000);
    }
}
