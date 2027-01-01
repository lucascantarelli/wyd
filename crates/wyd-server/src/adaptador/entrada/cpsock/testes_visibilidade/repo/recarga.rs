//! Apoio dos testes de persistência e ressincronização do personagem em cena.

use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;

use crate::dominio::score;

use super::sessao_apoio::sessao_confere;
use super::{ComercioDeTeste, RepoClientes};

impl ComercioDeTeste {
    pub(crate) fn definir_personagem_recarregado(&self, personagem: PersonagemResumo) {
        *self
            .personagem_recarregado
            .lock()
            .expect("personagem_recarregado") = Some(personagem);
    }

    pub(crate) fn definir_premio_de_nivel(&self, item: ItemResumo) {
        *self.premio_de_nivel.lock().expect("premio_de_nivel") = Some(item);
    }

    pub(crate) fn premio_de_nivel(&self) -> Option<ItemResumo> {
        *self.premio_de_nivel.lock().expect("premio_de_nivel")
    }

    pub(crate) fn personagem_recarregado(&self) -> Option<PersonagemResumo> {
        self.personagem_recarregado
            .lock()
            .expect("personagem_recarregado")
            .clone()
    }

    pub(crate) fn personagem_persistido(&self, character_id: u64) -> Option<PersonagemResumo> {
        self.persistidos
            .lock()
            .expect("persistidos")
            .iter()
            .find(|item| item.character_id.get() == character_id)
            .cloned()
    }

    fn guardar_personagem(&self, personagem: PersonagemResumo) {
        let mut lista = self.persistidos.lock().expect("persistidos");
        lista.retain(|item| item.character_id != personagem.character_id);
        lista.push(personagem);
    }
}

impl RepoClientes {
    pub(super) fn gravar_bonus(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &AlteracaoDeBonus,
    ) -> Result<(), StoreError> {
        self.validar_e_salvar(sessao, conta, personagem, |item| {
            aplicar_bonus_persistido(item, alteracao);
        })
    }

    pub(super) fn gravar_skill(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &AlteracaoDeSkill,
    ) -> Result<(), StoreError> {
        self.validar_e_salvar(sessao, conta, personagem, |item| {
            aplicar_skill_persistido(item, alteracao);
        })
    }

    fn validar_e_salvar(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        mutacao: impl FnOnce(&mut PersonagemResumo),
    ) -> Result<(), StoreError> {
        if !sessao_confere(self, sessao, conta, personagem) {
            return Err(StoreError::VersionConflict);
        }
        if let Some(erro) = self.comercio.falha.lock().expect("falha").take() {
            return Err(erro);
        }
        self.atualizar_personagem(conta, personagem, mutacao);
        Ok(())
    }

    pub(super) fn atualizar_personagem(
        &self,
        conta: AccountId,
        personagem: CharacterId,
        mutacao: impl FnOnce(&mut PersonagemResumo),
    ) {
        let Some(mut atual) = self
            .comercio
            .personagem_persistido(personagem.get())
            .or_else(|| self.iniciais.get(&conta.get()).cloned())
        else {
            return;
        };
        mutacao(&mut atual);
        atual.account_id = conta;
        self.comercio.guardar_personagem(atual);
    }
}

pub(super) fn aplicar_premio_de_nivel(personagem: &mut PersonagemResumo, premio: ItemResumo) {
    if let Some(slot) = personagem.carry.iter_mut().find(|slot| slot.index == 0) {
        *slot = premio;
    }
}

pub(super) fn aplicar_bonus_persistido(
    personagem: &mut PersonagemResumo,
    alteracao: &AlteracaoDeBonus,
) {
    personagem.score_bonus = alteracao.score_bonus_after;
    personagem.special_bonus = alteracao.special_bonus_after;
    if let Some([forca, inteligencia, destreza, constituicao]) = alteracao.atributos {
        personagem.base_score.strength = forca;
        personagem.base_score.intelligence = inteligencia;
        personagem.base_score.dexterity = destreza;
        personagem.base_score.constitution = constituicao;
    }
    if let Some(especiais) = alteracao.especial {
        for (destino, valor) in personagem.special.iter_mut().zip(especiais) {
            *destino = i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX });
        }
        personagem.base_score.special = personagem.special;
    }
    if let Some([hp_max, mp_max]) = alteracao.vida_max {
        personagem.hp_max = hp_max;
        personagem.mp_max = mp_max;
    }
    personagem.current_score = score::recalcular(personagem);
}

pub(super) fn aplicar_skill_persistido(
    personagem: &mut PersonagemResumo,
    alteracao: &AlteracaoDeSkill,
) {
    personagem.learned_skill_mask = alteracao.learned_skill_mask_after;
    personagem.skill_bonus = alteracao.skill_bonus_after;
    personagem.coin = alteracao.coin_after;
    personagem.current_score = alteracao.current_score;
}

pub(super) fn aplicar_recompensa(personagem: &mut PersonagemResumo, save: &CharacterRewardSave) {
    personagem.exp = save.exp_after;
    personagem.level = save.level_after;
    personagem.current_score.level = save.level_after;
    personagem.base_score.level = save.level_after;
    personagem.coin = save.coin_after;
    if let Some(bonus) = &save.bonus_de_nivel {
        personagem.score_bonus = bonus.score_bonus_after;
        personagem.special_bonus = bonus.special_bonus_after;
        personagem.skill_bonus = bonus.skill_bonus_after;
        personagem.base_score.ac = bonus.base_ac_after;
        if score::tem_base(personagem) {
            personagem.current_score = score::recalcular(personagem);
        }
        personagem.current_score.ac = bonus.current_ac_after;
    }
    for mudanca in &save.items {
        if let Some(slot) = personagem.carry.get_mut(usize::from(mudanca.slot)) {
            *slot = mudanca
                .after_item
                .unwrap_or(wyd_core::modelo::personagem::ItemResumo::VAZIO);
        }
    }
    if let Some(mudanca) = &save.equip {
        if let Some(slot) = personagem.equip.get_mut(usize::from(mudanca.slot)) {
            *slot = mudanca
                .after_item
                .unwrap_or(wyd_core::modelo::personagem::ItemResumo::VAZIO);
        }
    }
    if let Some(chaos) = &save.chaos {
        personagem.cp = chaos.cp_after;
        personagem.cur_kill = chaos.cur_kill_after;
        personagem.tot_kill = chaos.tot_kill_after;
    }
}
