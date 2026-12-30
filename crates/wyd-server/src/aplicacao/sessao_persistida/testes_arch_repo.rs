//! Dublê de `RepositorioSessao` e dados dos testes de quest/Arch.

use std::sync::{Arc, Mutex};

use wyd_core::dominio::arch::{
    planejar_conclusao_quest_arch, validar_criacao_arch, ConsumoDeArch, CriacaoDeArchGravada,
    EstadoDeArch, ItemConsumido, LugarDoItemArch, QuestArch, ITENS_QUEST_NOVO_COMECO,
    ITENS_QUEST_VIDA_ETERNA,
};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::sessao::{ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::personagem::NovoPersonagem;
use crate::porta::repositorio_sessao::RepositorioSessao;

pub(super) struct RepoArch {
    sessao: SessionSnapshot,
    conta: AccountId,
    personagem: CharacterId,
    pub(super) estado: Mutex<EstadoDeArch>,
    pub(super) quests: Mutex<Vec<QuestArch>>,
    pub(super) criado: Mutex<Option<NovoPersonagem>>,
}

impl RepoArch {
    pub(super) fn novo(estado: EstadoDeArch) -> Self {
        let conta = AccountId::novo(1);
        let personagem = CharacterId::novo(1);
        Self {
            sessao: SessionSnapshot {
                session_id: SessionId::novo(1),
                account_id: conta,
                character_id: Some(personagem),
                group_id: 1,
                channel: 1,
                client_version: 7662,
                opened_at_ms: 1,
                released_at_ms: None,
                released_reason: None,
            },
            conta,
            personagem,
            estado: Mutex::new(estado),
            quests: Mutex::new(Vec::new()),
            criado: Mutex::new(None),
        }
    }
}

impl RepositorioSessao for RepoArch {
    fn conta_por_login(&self, _login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(None)
    }

    fn abrir_sessao(
        &self,
        _conta: AccountId,
        _grupo: i16,
        _canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        Err(StoreError::Unavailable { retryable: false })
    }

    fn selecionar_personagem(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    fn liberar_sessao(&self, _sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok((sessao == self.sessao.session_id).then(|| self.sessao.clone()))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<wyd_core::modelo::sessao::CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let _ = conta;
        Ok(Vec::new())
    }

    fn estado_de_arch(&self, personagem: CharacterId) -> Result<Option<EstadoDeArch>, StoreError> {
        if personagem != self.personagem {
            return Ok(None);
        }
        Ok(Some(self.estado.lock().expect("estado").clone()))
    }

    fn concluir_quest_arch(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        if personagem != self.personagem {
            return Err(StoreError::VersionConflict);
        }
        let mut estado = self.estado.lock().expect("estado");
        let plano = planejar_conclusao_quest_arch(&estado, quest)
            .map_err(|_| StoreError::VersionConflict)?;
        let consumo = plano
            .into_iter()
            .map(|item| consumir(&mut estado, item))
            .collect();
        estado.quests[quest.indice()] = true;
        drop(estado);
        self.quests.lock().expect("quests").push(quest);
        Ok(consumo)
    }

    fn criar_arch(
        &self,
        _sessao: SessionId,
        conta: AccountId,
        mortal: CharacterId,
        novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        if conta != self.conta || mortal != self.personagem {
            return Err(StoreError::VersionConflict);
        }
        let mut estado = self.estado.lock().expect("estado");
        let criacao = validar_criacao_arch(&estado).map_err(|_| StoreError::VersionConflict)?;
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
        drop(estado);
        *self.criado.lock().expect("criado") = Some(novo);
        Ok(CriacaoDeArchGravada {
            arch_id: CharacterId::novo(99),
            consumo,
        })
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

pub(super) fn estado(level: i32) -> EstadoDeArch {
    let mut mochila = [ItemResumo::VAZIO; 64];
    for (slot, indice) in ITENS_QUEST_VIDA_ETERNA
        .iter()
        .chain(ITENS_QUEST_NOVO_COMECO.iter())
        .enumerate()
    {
        mochila[slot] = item(*indice);
    }
    EstadoDeArch {
        nome: "Mortal".to_owned(),
        mortal: true,
        nivel: level,
        quests: [false, false],
        equip: [ItemResumo::VAZIO; 16],
        mochila,
        vaga_1_livre: true,
    }
}

pub(super) fn item(indice: i16) -> ItemResumo {
    ItemResumo {
        index: indice,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

pub(super) fn app(repo: Arc<RepoArch>) -> SessoesDoCanal {
    SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
}
