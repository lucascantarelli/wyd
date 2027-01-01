//! Operações de cena de `_MSG_ApplyBonus`: resumo final e `UpdateScore` aos observadores.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::UpdateScore;

use super::fila::Quadro;
use super::CentralDeCena;

impl CentralDeCena {
    /// Atualiza em cena só os campos do `ApplyBonus`, preservando HP/MP correntes.
    pub(in crate::adaptador::entrada::cpsock) fn aplicar_bonus_em_cena(
        &self,
        sessao: SessionId,
        depois: &PersonagemResumo,
    ) -> Option<PersonagemResumo> {
        let mut mapa = self.trancar();
        let item = mapa.get_mut(&sessao)?;
        let personagem = &mut item.personagem;
        personagem.score_bonus = depois.score_bonus;
        personagem.special_bonus = depois.special_bonus;
        personagem.skill_bonus = depois.skill_bonus;
        personagem.learned_skill_mask = depois.learned_skill_mask;
        personagem.coin = depois.coin;
        personagem.base_score = depois.base_score;
        personagem.special = depois.special;
        personagem.hp_max = depois.hp_max;
        personagem.mp_max = depois.mp_max;
        if crate::dominio::score::tem_base(personagem) {
            personagem.current_score = crate::dominio::score::recalcular(personagem);
        } else {
            let hp = personagem.hp;
            let mp = personagem.mp;
            personagem.current_score = depois.current_score;
            personagem.current_score.hp = hp.min(personagem.current_score.max_hp);
            personagem.current_score.mp = mp.min(personagem.current_score.max_mp);
        }
        Some(personagem.clone())
    }

    /// Enfileira `UpdateScore` ao sujeito para cada observador que o vê.
    pub(in crate::adaptador::entrada::cpsock) fn anunciar_score_aos_observadores(
        &self,
        sessao: SessionId,
        score: UpdateScore,
    ) {
        let mapa = self.trancar();
        if !mapa.contains_key(&sessao) {
            return;
        }
        let id = super::super::selecao::client_id(sessao);
        for (outra, peer) in mapa.iter() {
            if *outra != sessao && peer.visiveis.contains(&sessao) {
                peer.fila.enviar(vec![Quadro::UpdateScore { id, score }]);
            }
        }
    }
}
