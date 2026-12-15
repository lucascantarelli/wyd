//! Elegibilidade da skill ao personagem (`C2`): classe, repetição, pré-requisito e linhagem.

use super::{Degrau, ErroSkill, Personagem, Skill};
use crate::dominio::personagem::linhagem::linhagem_compativel;

/// A skill precisa ser da classe do personagem e ainda não aprendida.
pub(super) fn validar_classe_e_repeticao(
    personagem: &Personagem,
    skill: &Skill,
) -> Result<(), ErroSkill> {
    if skill.classe != personagem.classe {
        return Err(ErroSkill::ClasseErrada);
    }
    if personagem.aprendidas.contains(&skill.id) {
        return Err(ErroSkill::JaAprendida);
    }
    Ok(())
}

/// Exige a skill anterior da mesma linhagem quando o catálogo declara uma.
pub(super) fn validar_prerequisito(
    personagem: &Personagem,
    skill: &Skill,
) -> Result<(), ErroSkill> {
    if let Some(prerequisito) = skill.prerequisito {
        if !personagem.aprendidas.contains(&prerequisito) {
            return Err(ErroSkill::Prerequisito);
        }
    }
    Ok(())
}

/// A 9ª skill só entra na linhagem guardada pela 8ª.
pub(super) fn validar_linhagem(personagem: &Personagem, skill: &Skill) -> Result<(), ErroSkill> {
    if skill.degrau == Degrau::Nona
        && !linhagem_compativel(personagem.linhagem_da_oitava, skill.linhagem)
    {
        return Err(ErroSkill::Prerequisito);
    }
    Ok(())
}
