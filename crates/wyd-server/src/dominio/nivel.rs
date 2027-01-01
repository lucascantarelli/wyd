//! Bônus de nível do Mortal (`CMob::CheckGetLevel`, `BASE_GetBonusScorePoint`).
//!
//! Fonte: `08584c4f:Source/Code/TMSrv/CMob.cpp:1113-1152`,
//! `08584c4f:Source/Code/Basedef.cpp:898-980` e
//! `08584c4f:tmserver/internal/handler/mobkilled.go:381-433`.
//! Arch/Celestial ficam `H` até o modelo de tier completo; cura cheia e status
//! também ficam fora desta fatia.

use wyd_core::modelo::personagem::{PersonagemResumo, ScoreResumo, Tier};
use wyd_core::modelo::recompensa::BonusDeNivel;

use super::score;

const MAX_LEVEL_DB: i32 = 400;

/// Resumo depois do nível e o bloco a persistir na mesma transação da recompensa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanoDeNivel {
    /// Resumo com nível, pontos e AC atualizados.
    pub depois: PersonagemResumo,
    /// Valores esperados/resultantes para CAS e gravação.
    pub bonus: BonusDeNivel,
}

/// Calcula os bônus dos níveis atravessados por um personagem Mortal.
///
/// Devolve `None` para tier não Mortal, subida inválida, classe inválida ou
/// quando o nível não aumenta; nesse caso nada é mutado.
#[must_use]
pub fn decidir_bonus_de_nivel(antes: &PersonagemResumo, level_after: i32) -> Option<PlanoDeNivel> {
    if antes.tier != Tier::Mortal
        || !(1..=MAX_LEVEL_DB).contains(&antes.level)
        || !(1..=MAX_LEVEL_DB).contains(&level_after)
        || level_after <= antes.level
    {
        return None;
    }
    let base = score::atributos_base(antes.class)?;
    let subiu = level_after - antes.level;
    let score_after = score_bonus_mortal(base, &antes.base_score, level_after);
    let special_after = antes.special_bonus.saturating_add(subiu.saturating_mul(2));
    let mut skill_after = antes.skill_bonus;
    for novo_nivel in (antes.level + 1)..=level_after {
        skill_after = skill_after.saturating_add(if novo_nivel >= 201 { 4 } else { 3 });
    }
    let base_ac_after = antes.base_score.ac.saturating_add(subiu);

    let mut depois = antes.clone();
    depois.level = level_after;
    depois.score_bonus = score_after;
    depois.special_bonus = special_after;
    depois.skill_bonus = skill_after;
    depois.base_score.level = level_after;
    depois.base_score.ac = base_ac_after;
    let current_ac_after = if score::tem_base(&depois) {
        depois.current_score = score::recalcular(&depois);
        depois.current_score.ac
    } else {
        let ac = antes.current_score.ac.saturating_add(subiu);
        depois.current_score.level = level_after;
        depois.current_score.ac = ac;
        ac
    };
    let bonus = BonusDeNivel {
        score_bonus_expected: antes.score_bonus,
        score_bonus_after: score_after,
        special_bonus_expected: antes.special_bonus,
        special_bonus_after: special_after,
        skill_bonus_expected: antes.skill_bonus,
        skill_bonus_after: skill_after,
        base_ac_expected: antes.base_score.ac,
        base_ac_after,
        current_ac_expected: antes.current_score.ac,
        current_ac_after,
    };
    Some(PlanoDeNivel { depois, bonus })
}

/// `BASE_GetBonusScorePoint` do Mortal: pontos por nível menos os já gastos.
fn score_bonus_mortal(base: [i32; 4], atributos: &ScoreResumo, level_db: i32) -> i32 {
    let lvl = i64::from(level_db) - 1;
    let totaluse = (i64::from(atributos.strength) - i64::from(base[0]))
        + (i64::from(atributos.intelligence) - i64::from(base[1]))
        + (i64::from(atributos.dexterity) - i64::from(base[2]))
        + (i64::from(atributos.constitution) - i64::from(base[3]));
    let mut leveluse = lvl * 5;
    if lvl >= 254 {
        leveluse += (lvl - 254) * 5;
    }
    if lvl >= 299 {
        leveluse += (lvl - 299) * 10;
    }
    if lvl >= 354 {
        leveluse += (lvl - 354) * -8;
    }
    i32::try_from((leveluse - totaluse).max(0)).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod testes;
