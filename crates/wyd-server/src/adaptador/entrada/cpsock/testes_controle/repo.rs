//! Repositório de sessões com identificadores únicos e aviso de liberação.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::super::testes_selecao::personagem;
use crate::porta::repositorio_sessao::RepositorioSessao;

/// Evento de liberação observado pelo repositório de teste.
pub(super) struct Liberacao {
    pub(super) sessao: u64,
    pub(super) motivo: ReleaseReason,
}

struct Estado {
    proximo: u64,
    sessoes: Vec<SessionSnapshot>,
}

/// Repositório em memória com três contas, sessões sequenciais e aviso de release.
pub(super) struct RepoControle {
    estado: Mutex<Estado>,
    aviso: Mutex<Option<mpsc::Sender<Liberacao>>>,
}

pub(super) fn repo_com_aviso() -> (Arc<RepoControle>, mpsc::Receiver<Liberacao>) {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(RepoControle {
        estado: Mutex::new(Estado {
            proximo: 11,
            sessoes: Vec::new(),
        }),
        aviso: Mutex::new(Some(tx)),
    });
    (repo, rx)
}

fn dados_da_conta(conta: AccountId) -> Option<(u64, &'static str)> {
    match conta.get() {
        7 => Some((33, "Caçadora")),
        8 => Some((34, "Guerreiro")),
        9 => Some((35, "Mestre")),
        _ => None,
    }
}

impl RepoControle {
    pub(super) fn sessoes(&self) -> Vec<SessionSnapshot> {
        self.estado
            .lock()
            .map(|estado| estado.sessoes.clone())
            .unwrap_or_default()
    }
}

impl RepositorioSessao for RepoControle {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        match login.trim().to_ascii_lowercase().as_str() {
            "teste01" => Ok(Some(AccountId::novo(7))),
            "teste02" => Ok(Some(AccountId::novo(8))),
            "teste03" => Ok(Some(AccountId::novo(9))),
            _ => Ok(None),
        }
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let session_id = SessionId::novo(estado.proximo);
        estado.proximo += 1;
        let snapshot = SessionSnapshot {
            session_id,
            account_id: conta,
            character_id: None,
            group_id: grupo,
            channel: canal,
            client_version: versao_cliente,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        };
        estado.sessoes.push(snapshot.clone());
        Ok(snapshot)
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(item) = estado
            .sessoes
            .iter_mut()
            .find(|item| item.session_id == sessao)
        else {
            return Err(StoreError::NotFound);
        };
        if item.account_id != conta || item.released_at_ms.is_some() || item.character_id.is_some()
        {
            return Err(StoreError::VersionConflict);
        }
        item.character_id = Some(personagem);
        Ok(())
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(item) = estado
            .sessoes
            .iter_mut()
            .find(|item| item.session_id == sessao)
        else {
            return Err(StoreError::NotFound);
        };
        if let Some(atual) = item.released_reason {
            return if atual == motivo {
                Ok(())
            } else {
                Err(StoreError::VersionConflict)
            };
        }
        item.released_at_ms = Some(2);
        item.released_reason = Some(motivo);
        let evento = Liberacao {
            sessao: sessao.get(),
            motivo,
        };
        if let Ok(guarda) = self.aviso.lock() {
            if let Some(tx) = guarda.as_ref() {
                let _ = tx.send(evento);
            }
        }
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self
            .sessoes()
            .into_iter()
            .find(|item| item.session_id == sessao))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let Some((id, nome)) = dados_da_conta(conta) else {
            return Ok(Vec::new());
        };
        let mut personagem = personagem(3, nome, id);
        personagem.account_id = conta;
        Ok(vec![personagem])
    }
}
