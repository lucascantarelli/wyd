//! Efeito da aquisição de skill no personagem (`C2`).

use super::{Degrau, Personagem, Skill};

/// Debita pontos, registra a skill e guarda a linhagem da 8ª.
pub(super) fn aplicar(personagem: &mut Personagem, skill: &Skill) {
    personagem.pontos -= skill.custo;
    personagem.aprendidas.push(skill.id);
    if skill.degrau == Degrau::Base && skill.ordem == 8 {
        // A 8ª é a última Base da linhagem; a nona guarda a linhagem escolhida.
        personagem.linhagem_da_oitava.get_or_insert(skill.linhagem);
    }
}
