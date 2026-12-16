//! `PortaDePersistencia` real do checkpoint de release da sessão.
//!
//! Cada entidade do mundo vinculada a um personagem selecionado grava a posição eventual
//! pelo adaptador PostgreSQL do contrato C4 (`CoreRepository`), através do caso de uso
//! do core. O servidor não conhece SQL nem tabela: compõe a porta com `SessaoPostgres`.

use std::collections::{HashMap, HashSet};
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

/// Porta de persistência real do checkpoint apoiada no adaptador C4 do `wyd-db`.
#[derive(Clone)]
pub struct CheckpointPostgres {
    sessao: Arc<SessaoPostgres>,
    alvos: Arc<Mutex<HashMap<EntityId, Alvo>>>,
    gravadas: Arc<Mutex<HashMap<SessionId, usize>>>,
    liberadas: Arc<Mutex<HashSet<EntityId>>>,
}

impl CheckpointPostgres {
    /// Monta a porta sobre a conexão de sessão/personagem compartilhada pelo canal.
    #[must_use]
    pub fn nova(sessao: Arc<SessaoPostgres>) -> Self {
        Self {
            sessao,
            alvos: Arc::new(Mutex::new(HashMap::new())),
            gravadas: Arc::new(Mutex::new(HashMap::new())),
            liberadas: Arc::new(Mutex::new(HashSet::new())),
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
        self.alvos
            .lock()
            .map_err(|_| String::from("registro de checkpoint indisponível"))?
            .insert(
                entidade,
                Alvo {
                    sessao,
                    conta,
                    personagem,
                },
            );
        if let Ok(mut liberadas) = self.liberadas.lock() {
            liberadas.remove(&entidade);
        }
        Ok(())
    }

    /// Remove os vínculos e a contagem de gravações da sessão liberada, preservando as demais.
    ///
    /// As entidades removidas passam a ser ignoradas em checkpoints seguintes: se o mundo ainda
    /// as mantiver antes do despawn, o release de outra sessão não falha com alvo ausente.
    pub fn limpar_sessao(&self, sessao: SessionId) {
        let mut removidas = Vec::new();
        {
            let mut alvos = self
                .alvos
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            alvos.retain(|id, alvo| {
                if alvo.sessao == sessao {
                    removidas.push(*id);
                    false
                } else {
                    true
                }
            });
        }
        if let Ok(mut liberadas) = self.liberadas.lock() {
            liberadas.extend(removidas);
        }
        self.gravadas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
    }

    /// Verifica se o checkpoint usa o mesmo `Arc<SessaoPostgres>` do CPSock (teste de composição).
    #[cfg(test)]
    pub(crate) fn compartilha_sessao(&self, sessao: &Arc<SessaoPostgres>) -> bool {
        Arc::ptr_eq(&self.sessao, sessao)
    }

    fn alvo(&self, entidade: EntityId) -> Result<Alvo, ErroPersistencia> {
        self.alvos
            .lock()
            .map_err(|_| ErroPersistencia::Invalida(String::from("registro indisponível")))?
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
        let alvo = match self.alvo(id) {
            Ok(alvo) => alvo,
            Err(erro) => {
                let ignorada = self
                    .liberadas
                    .lock()
                    .map(|ids| ids.contains(&id))
                    .unwrap_or(false);
                return if ignorada { Ok(()) } else { Err(erro) };
            }
        };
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
        let mut gravadas = self
            .gravadas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *gravadas.entry(alvo.sessao).or_default() += 1;
        Ok(())
    }
}

impl RelatorioDePosicoes for CheckpointPostgres {
    fn gravadas_da_sessao(&self, sessao: SessionId) -> usize {
        self.gravadas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&sessao)
            .copied()
            .unwrap_or(0)
    }

    fn limpar_sessao(&self, sessao: SessionId) {
        CheckpointPostgres::limpar_sessao(self, sessao);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use wyd_core::modelo::mundo::Mundo;

    fn porta_sem_servidor() -> CheckpointPostgres {
        let sessao =
            Arc::new(SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd").expect("pool preguiçoso"));
        CheckpointPostgres::nova(sessao)
    }

    fn entidade() -> (EntityId, Entidade) {
        let mut mundo = Mundo::new();
        let entidade = Entidade::default();
        let id = mundo.spawn(entidade);
        (id, entidade)
    }

    #[test]
    fn entidade_sem_vinculo_e_recusada_sem_consultar_banco() {
        let mut porta = porta_sem_servidor();
        let (id, entidade) = entidade();
        let erro = porta.salvar(id, entidade).expect_err("sem vínculo");
        assert!(matches!(erro, ErroPersistencia::Invalida(_)), "{erro:?}");
    }

    #[test]
    fn entidade_vinculada_sem_banco_vira_indisponivel() {
        let mut porta = porta_sem_servidor();
        let (id, entidade) = entidade();
        let sessao = SessionId::novo(1);
        porta
            .vincular(id, sessao, AccountId::novo(1), CharacterId::novo(1))
            .expect("vincular");
        let erro = porta.salvar(id, entidade).expect_err("sem servidor");
        assert!(
            matches!(erro, ErroPersistencia::Indisponivel(_)),
            "{erro:?}"
        );
        assert_eq!(
            porta.gravadas_da_sessao(sessao),
            0,
            "falha não conta gravação"
        );
    }

    #[test]
    fn limpar_sessao_remove_apenas_alvos_e_gravadas_da_sessao_liberada() {
        let mut porta = porta_sem_servidor();
        let mut mundo = Mundo::new();
        let ent_liberada = Entidade::default();
        let id_liberada = mundo.spawn(ent_liberada);
        let ent_outra = Entidade::default();
        let id_outra = mundo.spawn(ent_outra);
        let liberada = SessionId::novo(1);
        let outra = SessionId::novo(2);
        porta
            .vincular(
                id_liberada,
                liberada,
                AccountId::novo(1),
                CharacterId::novo(1),
            )
            .expect("vincular liberada");
        porta
            .vincular(id_outra, outra, AccountId::novo(2), CharacterId::novo(2))
            .expect("vincular outra");
        porta.gravadas.lock().expect("lock").insert(liberada, 2);
        porta.gravadas.lock().expect("lock").insert(outra, 1);

        porta.limpar_sessao(liberada);

        assert_eq!(porta.gravadas_da_sessao(liberada), 0);
        assert_eq!(porta.gravadas_da_sessao(outra), 1);
        assert_eq!(
            porta.salvar(id_liberada, ent_liberada),
            Ok(()),
            "entidade de sessão liberada é ignorada no próximo checkpoint"
        );
        let erro_outra = porta.salvar(id_outra, ent_outra).expect_err("sem banco");
        assert!(
            matches!(erro_outra, ErroPersistencia::Indisponivel(_)),
            "{erro_outra:?}"
        );
        assert_eq!(porta.gravadas_da_sessao(liberada), 0);
        assert_eq!(porta.gravadas_da_sessao(outra), 1);
    }
}
