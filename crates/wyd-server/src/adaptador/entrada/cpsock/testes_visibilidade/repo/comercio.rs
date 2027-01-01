//! Estado de comércio e do baú da conta e servidores de teste com catálogo/npcs.

use std::collections::HashMap;
use std::sync::Mutex;

use wyd_core::dominio::arch::{EstadoDeArch, QuestArch};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, ItemResumo, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::porta::core_repository::StoreError;

use crate::dominio::personagem::NovoPersonagem;
use crate::dominio::quest::{EstadoDaQuest, Progresso};
use crate::dominio::skill_master::DadosDeSkillMaster;
use crate::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};
use crate::porta::quest::AlteracaoDeQuest;
use crate::porta::repositorio_sessao::TrocaDePersonagem;

mod servidores;
mod skill;
pub(crate) use servidores::{
    servidor_com_dois_clientes_com_npcs, servidor_com_dois_clientes_com_npcs_e_bau,
    servidor_com_dois_clientes_com_npcs_e_bau_e_personagem,
    servidor_com_dois_clientes_com_npcs_e_comercio, servidor_com_equipe_e_comercio,
};

#[derive(Default)]
pub(crate) struct ComercioDeTeste {
    pub(crate) falha: Mutex<Option<StoreError>>,
    pub(crate) falha_hp: Mutex<Option<(u64, StoreError)>>,
    pub(crate) registros: Mutex<Vec<TrocaDePersonagem>>,
    pub(crate) bau: Mutex<BauDeConta>,
    pub(crate) personagem_recarregado: Mutex<Option<PersonagemResumo>>,
    pub(crate) falha_bau: Mutex<Option<StoreError>>,
    pub(crate) leituras_itens_bau: Mutex<usize>,
    pub(crate) leituras_bau_completas: Mutex<usize>,
    pub(crate) slots_itens_bau: Mutex<Vec<u8>>,
    pub(crate) leituras_moeda_bau: Mutex<usize>,
    pub(crate) moedas_bau: Mutex<Vec<MoedaDoBau>>,
    pub(crate) movimentos_bau: Mutex<Vec<MovimentoDoBau>>,
    pub(crate) falha_moeda_bau: Mutex<Option<StoreError>>,
    pub(crate) falha_item_bau: Mutex<Option<StoreError>>,
    pub(crate) estado_quest: Mutex<EstadoDaQuest>,
    pub(crate) alteracoes_quest: Mutex<Vec<AlteracaoDeQuest>>,
    pub(crate) falha_quest: Mutex<Option<StoreError>>,
    pub(crate) estado_arch: Mutex<Option<EstadoDeArch>>,
    pub(crate) quests_arch: Mutex<Vec<QuestArch>>,
    pub(crate) arch_criado: Mutex<Option<NovoPersonagem>>,
    pub(crate) falha_arch: Mutex<Option<StoreError>>,
    pub(crate) recompensas: Mutex<Vec<CharacterRewardSave>>,
    pub(crate) persistidos: Mutex<Vec<PersonagemResumo>>,
    pub(crate) premio_de_nivel: Mutex<Option<ItemResumo>>,
    pub(crate) skills_master: Mutex<HashMap<i16, DadosDeSkillMaster>>,
}

impl ComercioDeTeste {
    pub(crate) fn registros(&self) -> Vec<TrocaDePersonagem> {
        self.registros.lock().expect("registros").clone()
    }

    pub(crate) fn recompensas(&self) -> Vec<CharacterRewardSave> {
        self.recompensas.lock().expect("recompensas").clone()
    }

    pub(crate) fn aplicar_recompensa(&self, save: CharacterRewardSave) -> Result<(), StoreError> {
        self.recompensas.lock().expect("recompensas").push(save);
        Ok(())
    }

    pub(crate) fn falhar_uma_vez(&self, erro: StoreError) {
        *self.falha.lock().expect("falha") = Some(erro);
    }

    pub(crate) fn falhar_hp_uma_vez(&self, personagem: u64, erro: StoreError) {
        *self.falha_hp.lock().expect("falha_hp") = Some((personagem, erro));
    }

    pub(crate) fn tomar_falha_hp(&self, personagem: u64) -> Option<StoreError> {
        let mut falha = self.falha_hp.lock().expect("falha_hp");
        if falha.as_ref().is_some_and(|(alvo, _)| *alvo == personagem) {
            falha.take().map(|(_, erro)| erro)
        } else {
            None
        }
    }

    pub(crate) fn com_bau(bau: BauDeConta) -> Self {
        Self {
            bau: Mutex::new(bau),
            ..Self::default()
        }
    }

    pub(crate) fn carregar_bau(&self) -> Result<BauDeConta, StoreError> {
        if let Some(erro) = self.falha_bau.lock().expect("falha_bau").take() {
            return Err(erro);
        }
        Ok(self.bau.lock().expect("bau").clone())
    }

    pub(crate) fn registro_carregar_bau(&self) -> Result<BauDeConta, StoreError> {
        *self
            .leituras_bau_completas
            .lock()
            .expect("leituras_bau_completas") += 1;
        self.carregar_bau()
    }

    pub(crate) fn registro_carregar_item_bau(
        &self,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        *self.leituras_itens_bau.lock().expect("leituras_itens_bau") += 1;
        self.slots_itens_bau
            .lock()
            .expect("slots_itens_bau")
            .push(slot);
        self.carregar_bau()
            .map(|bau| bau.itens.into_iter().find(|item| item.slot == slot))
    }

    pub(crate) fn registro_carregar_moeda_bau(&self) -> Result<i64, StoreError> {
        *self.leituras_moeda_bau.lock().expect("leituras_moeda_bau") += 1;
        Ok(self.bau.lock().expect("bau").coin)
    }

    pub(crate) fn leituras_do_bau(&self) -> (usize, usize) {
        (
            *self.leituras_itens_bau.lock().expect("leituras_itens_bau"),
            *self.leituras_moeda_bau.lock().expect("leituras_moeda_bau"),
        )
    }

    pub(crate) fn leituras_bau_completas(&self) -> usize {
        *self
            .leituras_bau_completas
            .lock()
            .expect("leituras_bau_completas")
    }

    /// Slots do baú consultados nas leituras por slot.
    pub(crate) fn slots_do_bau_lidos(&self) -> Vec<u8> {
        self.slots_itens_bau
            .lock()
            .expect("slots_itens_bau")
            .clone()
    }

    pub(crate) fn falhar_bau_uma_vez(&self, erro: StoreError) {
        *self.falha_bau.lock().expect("falha_bau") = Some(erro);
    }

    pub(crate) fn moedas_bau(&self) -> Vec<MoedaDoBau> {
        self.moedas_bau.lock().expect("moedas_bau").clone()
    }

    pub(crate) fn movimentos_bau(&self) -> Vec<MovimentoDoBau> {
        self.movimentos_bau.lock().expect("movimentos_bau").clone()
    }

    pub(crate) fn falhar_moeda_uma_vez(&self, erro: StoreError) {
        *self.falha_moeda_bau.lock().expect("falha_moeda_bau") = Some(erro);
    }

    pub(crate) fn falhar_item_uma_vez(&self, erro: StoreError) {
        *self.falha_item_bau.lock().expect("falha_item_bau") = Some(erro);
    }

    pub(crate) fn aplicar_moeda(&self, moeda: MoedaDoBau) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_moeda_bau.lock().expect("falha_moeda_bau").take() {
            return Err(erro);
        }
        self.bau.lock().expect("bau").coin = moeda.moeda_bau_resultante;
        self.moedas_bau.lock().expect("moedas_bau").push(moeda);
        Ok(())
    }

    pub(crate) fn estado_da_quest(&self) -> Result<EstadoDaQuest, StoreError> {
        if let Some(erro) = self.falha_quest.lock().expect("falha_quest").take() {
            return Err(erro);
        }
        Ok(*self.estado_quest.lock().expect("estado_quest"))
    }

    pub(crate) fn definir_quest(&self, progresso: Progresso, mortal: bool) {
        let mut estado = self.estado_quest.lock().expect("estado_quest");
        estado.progresso = progresso;
        estado.mortal = mortal;
    }

    pub(crate) fn alteracoes_quest(&self) -> Vec<AlteracaoDeQuest> {
        self.alteracoes_quest
            .lock()
            .expect("alteracoes_quest")
            .clone()
    }

    pub(crate) fn falhar_quest_uma_vez(&self, erro: StoreError) {
        *self.falha_quest.lock().expect("falha_quest") = Some(erro);
    }

    pub(crate) fn aplicar_quest(&self, alteracao: AlteracaoDeQuest) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_quest.lock().expect("falha_quest").take() {
            return Err(erro);
        }
        if let Some(progresso) = Progresso::de_etapas(alteracao.etapa_resultante) {
            self.estado_quest.lock().expect("estado_quest").progresso = progresso;
        }
        self.alteracoes_quest
            .lock()
            .expect("alteracoes_quest")
            .push(alteracao);
        Ok(())
    }

    pub(crate) fn aplicar_item(&self, movimento: MovimentoDoBau) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_item_bau.lock().expect("falha_item_bau").take() {
            return Err(erro);
        }
        let mut bau = self.bau.lock().expect("bau");
        for (local, resultado) in [
            (movimento.origem, movimento.origem_resultante),
            (movimento.destino, movimento.destino_resultante),
        ] {
            if let LocalDeItem::Bau { slot } = local {
                bau.itens.retain(|item| item.slot != slot);
                if let Some(item) = resultado {
                    bau.itens.push(ItemBau { slot, item });
                }
            }
        }
        bau.itens.sort_by_key(|item| item.slot);
        drop(bau);
        self.movimentos_bau
            .lock()
            .expect("movimentos_bau")
            .push(movimento);
        Ok(())
    }
}
