//! Apoio dos testes de persistência e ressincronização do personagem em cena.

use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;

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

pub(super) fn aplicar_recompensa(personagem: &mut PersonagemResumo, save: &CharacterRewardSave) {
    personagem.exp = save.exp_after;
    personagem.level = save.level_after;
    personagem.current_score.level = save.level_after;
    personagem.base_score.level = save.level_after;
    personagem.coin = save.coin_after;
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
