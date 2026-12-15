//! Limites e custo da aquisição de skill (`C2`).

use super::{ErroSkill, Personagem, Skill};

/// Verifica limite de 24 skills, nível, fama e pontos na ordem documentada.
pub(super) fn validar(personagem: &Personagem, skill: &Skill) -> Result<(), ErroSkill> {
    if personagem.aprendidas.len() >= 24 {
        return Err(ErroSkill::Limite);
    }
    if personagem.nivel < skill.nivel_minimo {
        return Err(ErroSkill::NivelBaixo);
    }
    if personagem.fama < skill.fama_minima {
        return Err(ErroSkill::FamaInsuficiente);
    }
    if personagem.pontos < skill.custo {
        return Err(ErroSkill::PontosInsuficientes);
    }
    Ok(())
}
