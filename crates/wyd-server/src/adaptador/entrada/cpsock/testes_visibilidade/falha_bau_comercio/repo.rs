//! Repositório em memória com CAS real para injeção de queda no baú e no comércio.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, ItemResumo, PersonagemResumo};
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use crate::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};
use crate::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

struct Estado {
    personagem: PersonagemResumo,
    bau: BauDeConta,
    versao: i64,
    operacoes: usize,
}

pub(super) struct Retrato {
    pub(super) personagem: PersonagemResumo,
    pub(super) bau: BauDeConta,
    pub(super) versao: i64,
    pub(super) operacoes: usize,
}

pub(super) struct RepoDeFalha {
    estado: Mutex<Estado>,
    sessao: Mutex<Option<SessionSnapshot>>,
    proxima_sessao: AtomicU64,
}

fn ler(estado: &Estado, local: LocalDeItem) -> Option<ItemResumo> {
    let item = match local {
        LocalDeItem::Equipamento { slot } => estado.personagem.equip[usize::from(slot)],
        LocalDeItem::Mochila { slot } => estado.personagem.carry[usize::from(slot)],
        LocalDeItem::Bau { slot } => estado.bau.itens.iter().find(|i| i.slot == slot)?.item,
    };
    (item.index > 0).then_some(item)
}

fn escrever(estado: &mut Estado, local: LocalDeItem, item: Option<ItemResumo>) {
    match local {
        LocalDeItem::Equipamento { slot } => {
            estado.personagem.equip[usize::from(slot)] = item.unwrap_or(ItemResumo::VAZIO);
        }
        LocalDeItem::Mochila { slot } => {
            estado.personagem.carry[usize::from(slot)] = item.unwrap_or(ItemResumo::VAZIO);
        }
        LocalDeItem::Bau { slot } => {
            estado.bau.itens.retain(|i| i.slot != slot);
            if let Some(item) = item {
                estado.bau.itens.push(ItemBau { slot, item });
            }
            estado.bau.itens.sort_by_key(|i| i.slot);
        }
    }
}

impl RepoDeFalha {
    pub(super) fn novo(personagem: PersonagemResumo, bau: BauDeConta) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            estado: Mutex::new(Estado {
                personagem,
                bau,
                versao: 0,
                operacoes: 0,
            }),
            sessao: Mutex::new(None),
            proxima_sessao: AtomicU64::new(11),
        })
    }

    pub(super) fn retrato(&self) -> Retrato {
        let estado = self.estado.lock().expect("estado");
        Retrato {
            personagem: estado.personagem.clone(),
            bau: estado.bau.clone(),
            versao: estado.versao,
            operacoes: estado.operacoes,
        }
    }
}

impl RepositorioSessao for RepoDeFalha {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(login
            .eq_ignore_ascii_case("teste01")
            .then(|| AccountId::novo(7)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        if conta.get() != 7 {
            return Err(StoreError::NotFound);
        }
        let mut atual = self.sessao.lock().expect("sessao");
        if atual.as_ref().is_some_and(|s| s.released_at_ms.is_none()) {
            return Err(StoreError::VersionConflict);
        }
        let snapshot = SessionSnapshot {
            session_id: SessionId::novo(self.proxima_sessao.fetch_add(1, Ordering::SeqCst)),
            account_id: conta,
            character_id: None,
            group_id: grupo,
            channel: canal,
            client_version: versao_cliente,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        };
        *atual = Some(snapshot.clone());
        Ok(snapshot)
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        let atual = self.sessao.lock().expect("sessao");
        match atual.as_ref() {
            Some(s)
                if s.session_id == sessao
                    && s.account_id == conta
                    && s.released_at_ms.is_none()
                    && personagem.get() == 33 =>
            {
                Ok(())
            }
            _ => Err(StoreError::VersionConflict),
        }
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        let mut atual = self.sessao.lock().expect("sessao");
        let Some(snapshot) = atual.as_mut().filter(|s| s.session_id == sessao) else {
            return Err(StoreError::NotFound);
        };
        if snapshot.released_at_ms.is_none() {
            snapshot.released_at_ms = Some(1);
            snapshot.released_reason = Some(motivo);
        }
        Ok(())
    }

    fn carregar_sessao(&self, _sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self.sessao.lock().expect("sessao").clone())
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        if conta.get() != 7 {
            return Ok(Vec::new());
        }
        Ok(vec![self.estado.lock().expect("estado").personagem.clone()])
    }

    fn carregar_bau(&self, _conta: AccountId) -> Result<BauDeConta, StoreError> {
        Ok(self.estado.lock().expect("estado").bau.clone())
    }

    fn carregar_item_do_bau(
        &self,
        _conta: AccountId,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        Ok(self
            .estado
            .lock()
            .expect("estado")
            .bau
            .itens
            .iter()
            .find(|item| item.slot == slot)
            .cloned())
    }

    fn carregar_moeda_do_bau(&self, _conta: AccountId) -> Result<i64, StoreError> {
        Ok(self.estado.lock().expect("estado").bau.coin)
    }

    fn aplicar_comercio(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        troca: TrocaDePersonagem,
    ) -> Result<(), StoreError> {
        let mut estado = self.estado.lock().expect("estado");
        let local = if troca.slot < 16 {
            LocalDeItem::Equipamento { slot: troca.slot }
        } else {
            LocalDeItem::Mochila {
                slot: troca.slot - 16,
            }
        };
        if estado.personagem.coin != troca.moeda_esperada
            || ler(&estado, local) != troca.item_esperado
        {
            return Err(StoreError::VersionConflict);
        }
        estado.personagem.coin = troca.moeda_resultante;
        escrever(&mut estado, local, troca.item_resultante);
        estado.versao += 1;
        estado.operacoes += 1;
        Ok(())
    }

    fn aplicar_moeda_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        moeda: MoedaDoBau,
    ) -> Result<(), StoreError> {
        let mut estado = self.estado.lock().expect("estado");
        if estado.personagem.coin != moeda.moeda_personagem_esperada
            || estado.bau.coin != moeda.moeda_bau_esperada
        {
            return Err(StoreError::VersionConflict);
        }
        estado.personagem.coin = moeda.moeda_personagem_resultante;
        estado.bau.coin = moeda.moeda_bau_resultante;
        estado.versao += 1;
        estado.operacoes += 1;
        Ok(())
    }

    fn aplicar_item_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        movimento: MovimentoDoBau,
    ) -> Result<(), StoreError> {
        let mut estado = self.estado.lock().expect("estado");
        if ler(&estado, movimento.origem) != movimento.origem_esperada
            || ler(&estado, movimento.destino) != movimento.destino_esperado
        {
            return Err(StoreError::VersionConflict);
        }
        escrever(&mut estado, movimento.origem, movimento.origem_resultante);
        escrever(&mut estado, movimento.destino, movimento.destino_resultante);
        estado.versao += 1;
        estado.operacoes += 1;
        Ok(())
    }
}
