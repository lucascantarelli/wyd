//! Dublê do estado e das operações do fluxo Mortal→Arch no repositório de teste.

use wyd_core::dominio::arch::{
    planejar_conclusao_quest_arch, validar_criacao_arch, ConsumoDeArch, CriacaoDeArchGravada,
    EstadoDeArch, ItemConsumido, LugarDoItemArch, QuestArch,
};
use wyd_core::modelo::id::CharacterId;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;

use super::comercio::ComercioDeTeste;
use crate::dominio::personagem::NovoPersonagem;

impl ComercioDeTeste {
    pub(crate) fn estado_de_arch(&self) -> Result<Option<EstadoDeArch>, StoreError> {
        if let Some(erro) = self.falha_arch.lock().expect("falha_arch").take() {
            return Err(erro);
        }
        Ok(self.estado_arch.lock().expect("estado_arch").clone())
    }

    pub(crate) fn definir_estado_arch(&self, estado: EstadoDeArch) {
        *self.estado_arch.lock().expect("estado_arch") = Some(estado);
    }

    pub(crate) fn concluir_quest_arch(
        &self,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        if let Some(erro) = self.falha_arch.lock().expect("falha_arch").take() {
            return Err(erro);
        }
        let mut guard = self.estado_arch.lock().expect("estado_arch");
        let Some(estado) = guard.as_mut() else {
            return Err(StoreError::NotFound);
        };
        let plano = planejar_conclusao_quest_arch(estado, quest)
            .map_err(|_| StoreError::VersionConflict)?;
        let consumo = plano
            .into_iter()
            .map(|item| consumir(estado, item))
            .collect();
        estado.quests[quest.indice()] = true;
        drop(guard);
        self.quests_arch.lock().expect("quests_arch").push(quest);
        Ok(consumo)
    }

    pub(crate) fn criar_arch(
        &self,
        novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        if let Some(erro) = self.falha_arch.lock().expect("falha_arch").take() {
            return Err(erro);
        }
        let mut guard = self.estado_arch.lock().expect("estado_arch");
        let Some(estado) = guard.as_mut() else {
            return Err(StoreError::NotFound);
        };
        let criacao = validar_criacao_arch(estado).map_err(|_| StoreError::VersionConflict)?;
        let mut consumo = Vec::with_capacity(2);
        for slot in [criacao.pedra_slot, criacao.sephirot_slot] {
            let indice = usize::from(slot);
            let esperado = estado.equip[indice];
            estado.equip[indice] = ItemResumo::VAZIO;
            consumo.push(ConsumoDeArch {
                lugar: LugarDoItemArch::Equipamento,
                slot,
                esperado,
                resultado: None,
            });
        }
        drop(guard);
        *self.arch_criado.lock().expect("arch_criado") = Some(novo);
        Ok(CriacaoDeArchGravada {
            arch_id: CharacterId::novo(99),
            consumo,
        })
    }

    pub(crate) fn quests_arch(&self) -> Vec<QuestArch> {
        self.quests_arch.lock().expect("quests_arch").clone()
    }

    pub(crate) fn arch_criado(&self) -> Option<NovoPersonagem> {
        self.arch_criado.lock().expect("arch_criado").clone()
    }

    pub(crate) fn falhar_arch_uma_vez(&self, erro: StoreError) {
        *self.falha_arch.lock().expect("falha_arch") = Some(erro);
    }
}

fn consumir(estado: &mut EstadoDeArch, item: ItemConsumido) -> ConsumoDeArch {
    let slot = usize::from(item.slot);
    let atual = match item.lugar {
        LugarDoItemArch::Equipamento => &mut estado.equip[slot],
        LugarDoItemArch::Mochila => &mut estado.mochila[slot],
    };
    let esperado = *atual;
    let resultado = (esperado.qty > 1).then(|| {
        let mut resultado = esperado;
        resultado.qty -= 1;
        *atual = resultado;
        resultado
    });
    if resultado.is_none() {
        *atual = ItemResumo::VAZIO;
    }
    ConsumoDeArch {
        lugar: item.lugar,
        slot: item.slot,
        esperado,
        resultado,
    }
}
