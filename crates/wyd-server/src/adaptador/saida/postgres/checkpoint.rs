//! `PortaDePersistencia` real do checkpoint de release da sessão.
//!
//! Cada entidade do mundo vinculada a um personagem selecionado grava a posição eventual
//! pelo adaptador PostgreSQL do contrato C4 (`CoreRepository`), através do caso de uso
//! do core. O servidor não conhece SQL nem tabela: compõe a porta com `SessaoPostgres`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::{AccountId, CharacterId, EntityId, SessionId};
use wyd_core::porta::core_repository::StoreError;
use wyd_core::porta::persistencia::{ErroPersistencia, PortaDePersistencia};

use super::sessao::SessaoPostgres;
use crate::porta::checkpoint::RelatorioDePosicoes;

/// Sessão e personagem donos da posição de uma entidade do mundo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Alvo {
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
}

/// Vínculos e contagem de gravações mantidos sob o mesmo lock para limpeza atômica.
#[derive(Default)]
struct Estado {
    alvos: HashMap<EntityId, Alvo>,
    gravadas: HashMap<SessionId, usize>,
}

impl Estado {
    fn registrar(&mut self, entidade: EntityId, alvo: Alvo) {
        if self.alvos.get(&entidade) == Some(&alvo) {
            *self.gravadas.entry(alvo.sessao).or_default() += 1;
        }
    }
}

/// Porta de persistência real do checkpoint apoiada no adaptador C4 do `wyd-db`.
#[derive(Clone)]
pub struct CheckpointPostgres {
    sessao: Arc<SessaoPostgres>,
    estado: Arc<Mutex<Estado>>,
}

impl CheckpointPostgres {
    /// Monta a porta sobre a conexão de sessão/personagem compartilhada pelo canal.
    #[must_use]
    pub fn nova(sessao: Arc<SessaoPostgres>) -> Self {
        Self {
            sessao,
            estado: Arc::new(Mutex::new(Estado::default())),
        }
    }

    /// Vincula a entidade à sessão viva e ao personagem que serão gravados no checkpoint.
    ///
    /// # Errors
    ///
    /// Devolve erro de estado interno quando o registro compartilhado foi envenenado.
    pub fn vincular(
        &self,
        entidade: EntityId,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), String> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| String::from("registro de checkpoint indisponível"))?;
        estado.alvos.retain(|_, alvo| alvo.sessao != sessao);
        estado.alvos.insert(
            entidade,
            Alvo {
                sessao,
                conta,
                personagem,
            },
        );
        Ok(())
    }

    /// Remove o alvo de uma entidade que saiu do mundo, sem tocar nas demais.
    pub fn desvincular(&self, entidade: EntityId) {
        self.estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .alvos
            .remove(&entidade);
    }

    /// Remove os vínculos e a contagem de gravações da sessão liberada, preservando as demais.
    ///
    /// O mesmo lock cobre `alvos` e `gravadas`; não guarda ids de entidades removidas porque o
    /// despawn no mundo acontece antes desta limpeza.
    pub fn limpar_sessao(&self, sessao: SessionId) {
        let mut estado = self
            .estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        estado.alvos.retain(|_, alvo| alvo.sessao != sessao);
        estado.gravadas.remove(&sessao);
    }

    #[cfg(test)]
    pub(crate) fn total_alvos(&self) -> usize {
        self.estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .alvos
            .len()
    }

    /// Verifica se o checkpoint usa o mesmo `Arc<SessaoPostgres>` do CPSock (teste de composição).
    #[cfg(test)]
    pub(crate) fn compartilha_sessao(&self, sessao: &Arc<SessaoPostgres>) -> bool {
        Arc::ptr_eq(&self.sessao, sessao)
    }

    fn alvo(&self, entidade: EntityId) -> Result<Alvo, ErroPersistencia> {
        self.estado
            .lock()
            .map_err(|_| ErroPersistencia::Invalida(String::from("registro indisponível")))?
            .alvos
            .get(&entidade)
            .copied()
            .ok_or_else(|| {
                ErroPersistencia::Invalida(format!(
                    "entidade {} sem personagem vinculado",
                    entidade.get()
                ))
            })
    }
}

impl PortaDePersistencia for CheckpointPostgres {
    fn salvar(&mut self, id: EntityId, entidade: Entidade) -> Result<(), ErroPersistencia> {
        let alvo = self.alvo(id)?;
        let resultado = self.sessao.em_contexto(|| {
            let mut repositorio = self.sessao.core();
            wyd_core::aplicacao::sessao::salvar_posicao_personagem(
                &mut repositorio,
                alvo.sessao,
                alvo.personagem,
                entidade.posicao,
            )
        });
        resultado.map_err(|erro| match erro {
            StoreError::Unavailable { .. } | StoreError::CommitUncertain => {
                ErroPersistencia::Indisponivel(format!("{erro:?}"))
            }
            StoreError::NotFound
            | StoreError::VersionConflict
            | StoreError::InvariantViolation(_) => ErroPersistencia::Invalida(format!("{erro:?}")),
        })?;
        let mut estado = self
            .estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        estado.registrar(id, alvo);
        Ok(())
    }
}

impl RelatorioDePosicoes for CheckpointPostgres {
    fn gravadas_da_sessao(&self, sessao: SessionId) -> usize {
        self.estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .gravadas
            .get(&sessao)
            .copied()
            .unwrap_or(0)
    }

    fn limpar_sessao(&self, sessao: SessionId) {
        CheckpointPostgres::limpar_sessao(self, sessao);
    }
}

#[cfg(test)]
mod testes;
