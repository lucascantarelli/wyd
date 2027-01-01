//! Derivação do `skill_bonus` por nível e skills aprendidas (`BASE_GetBonusSkillPoint`).
//!
//! Fonte: `08584c4f:Source/Code/Basedef.cpp:850-896`. No modelo atual,
//! `game.character_skill` guarda as skills aprendidas e o custo somado vem de
//! `content.skill_catalog.skill_point`; `PilulaOrc` ainda não tem campo no modelo
//! e entra como parâmetro explícito (`H`). `Tier::Outro` fica fora (`H`).

use wyd_core::modelo::personagem::{PersonagemResumo, Tier};

const BONUS_ARCH: i64 = 112;
const BONUS_PILULA_ORC: i64 = 9;

/// Deriva `skill_bonus` a partir do nível, tier e custo das skills aprendidas.
///
/// O nível do banco é 1-based e vira 0-based como em `CurrentScore.Level`.
/// Devolve `None` para `Tier::Outro`, classe fora de `0..=3`, nível menor que
/// 1 ou custo negativo; o chamador preserva o valor persistido.
#[must_use]
pub fn derivar_skill_bonus(
    personagem: &PersonagemResumo,
    custo_skills_aprendidas: i32,
    pilula_orc: bool,
) -> Option<i32> {
    if personagem.tier == Tier::Outro
        || !(0..=3).contains(&personagem.class)
        || personagem.level < 1
        || custo_skills_aprendidas < 0
    {
        return None;
    }
    let lvl = i64::from(personagem.level) - 1;
    let mut total = lvl * 3;
    if personagem.tier == Tier::Arch {
        total += BONUS_ARCH;
    }
    // A referência soma +1500 a ClassMaster não Arch/Mortal; o modelo atual
    // agrupa esses tiers em `Tier::Outro`, que fica `H` sem derivação.
    let modulo = lvl - 199;
    if modulo > 0 {
        total += modulo;
    }
    if pilula_orc {
        total += BONUS_PILULA_ORC;
    }
    let restante = total - i64::from(custo_skills_aprendidas);
    Some(i32::try_from(restante.max(0)).unwrap_or(i32::MAX))
}

#[cfg(test)]
mod testes;
