//! Drop do 7662 — **divisor por slot**, com escala por nível, bônus do matador e grupo 8–11.
//!
//! Fonte primária: `TMSrv/MobKilled.cpp:2758-2887` + `Basedef.cpp:222-239`
//! (`g_pDropRate`/`g_pDropBonus`). A regra é `rand() % divisor == 0`; o divisor maior é mais
//! raro. Slots 8–10 usam sempre 4, o slot 11 é o fallback garantido (divisor 1) e o grupo
//! entrega no máximo um item. `drops` fica para o contrato puro do roll; `divisor_efetivo`
//! e `confirma_drop` aplicam a fórmula completa na ordem da referência.
//!
//! Limites desta etapa: o bônus de gema de diamante e o `SetItemBonus` (sorteio de
//! atributos do item dropado) não entram aqui — dependem de metadados que o catálogo atual
//! não guarda. O bônus de fada chega em `ContextoDeDrop::bonus_jogador`, calculado pelo
//! servidor a partir do `Equip[13]`.

use crate::modelo::item::SlotDivisor;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 2;

/// Quantidade de slots de `Carry[64]` do template de mob.
pub const SLOTS_DE_CARRY: usize = 64;

/// Teto do divisor efetivo antes do roll (`MobKilled.cpp`, `32000`).
pub const TETO_DO_DIVISOR: u32 = 32_000;

/// `g_pDropBonus[slot]` neutro (`100`) em todos os slots (`Basedef.cpp`).
pub const BONUS_BASE_DO_SLOT: i32 = 100;

/// Contexto do matador aplicado ao divisor de drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ContextoDeDrop {
    /// `DropBonus` do matador (fada/evento); `0` é neutro.
    pub bonus_jogador: i32,
    /// `Rsv & 4` do matador: ativa o ajuste por `Special[2]`.
    pub rsv_quatro: bool,
    /// `CurrentScore.Special[2]`, usado só com `rsv_quatro`.
    pub special2: i32,
}

/// Divisor base de drop por slot (`g_pDropRate` do 7662, `Basedef.cpp:222-239`).
///
/// Os slots 8–11 estão em 4 na tabela original; o efetivo força 4 em 8–10 e 1 no slot 11
/// (fallback garantido). O sorteio e a montagem da mochila ficam no servidor.
#[must_use]
pub fn divisor_base(slot: u8) -> SlotDivisor {
    let raw = match slot {
        0..=7 => 900,
        8..=11 => 4,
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
/// zero: o legado trata `rate = 0` como queda garantida.
#[must_use]
pub fn drops(divisor: SlotDivisor, roll: u32) -> bool {
    divisor.raw() <= 1 || roll.is_multiple_of(divisor.raw())
}

/// Divisor efetivo do slot: bônus do matador, escala pelo nível do mob, `Rsv & 4`,
/// overrides dos slots 8–11 e teto de 32 000, na ordem de `MobKilled.cpp`.
#[must_use]
pub fn divisor_efetivo(slot: u8, nivel_mob: i32, contexto: ContextoDeDrop) -> SlotDivisor {
    let mut taxa = i64::from(divisor_base(slot).raw());
    let bonus = i64::from(BONUS_BASE_DO_SLOT) + i64::from(contexto.bonus_jogador);
    if bonus != i64::from(BONUS_BASE_DO_SLOT) {
        // `MobKilled.cpp` divide por `bonus + 1`; o piso em 1 evita divisão por zero
        // quando um bônus hostil leva o total a -1.
        let fator = 10_000 / (bonus + 1).max(1);
        taxa = fator * taxa / 100;
    }
    taxa = escala_por_nivel(taxa, slot, nivel_mob);
    if contexto.rsv_quatro {
        let special2 = i64::from(contexto.special2) / 10 + 10;
        taxa = (100 - special2) * taxa / 100;
    }
    taxa = match slot {
        8..=10 => 4,
        11 => 1,
        _ => taxa,
    };
    let taxa = taxa.clamp(0, i64::from(TETO_DO_DIVISOR));
    SlotDivisor::new(u32::try_from(taxa).unwrap_or(0))
}

fn escala_por_nivel(mut taxa: i64, slot: u8, nivel: i32) -> i64 {
    if slot < 60 {
        if slot / 8 <= 2 {
            let percentual = match nivel {
                i32::MIN..=9 => 4,
                10..=19 => 5,
                20..=29 => 6,
                30..=39 => 7,
                40..=59 => 8,
                _ => 99,
            };
            taxa = percentual * taxa / 100;
        }
    } else {
        let percentual = match nivel {
            i32::MIN..=169 => 90,
            170..=199 => 60,
            200..=229 => 50,
            230..=254 => 43,
            255..=319 => 38,
            _ => 50,
        };
        taxa = percentual * taxa / 100;
    }
    taxa
}

/// Rola um slot com a ordem exata de `rand()` da referência.
///
/// Para divisor zero não consome RNG e cai sempre; para divisor positivo consome
/// `rng() % divisor` (inclusive no slot 11, cujo divisor forçado é 1). Cai quando o resto
/// é zero ou no slot 11; o chamador ainda aplica os filtros de item depois do roll.
pub fn confirma_drop(
    slot: u8,
    nivel_mob: i32,
    contexto: ContextoDeDrop,
    rng: &mut impl FnMut() -> u32,
) -> bool {
    let divisor = divisor_efetivo(slot, nivel_mob, contexto).raw();
    if divisor == 0 {
        return true;
    }
    rng().is_multiple_of(divisor) || slot == 11
}

#[cfg(test)]
mod testes;
