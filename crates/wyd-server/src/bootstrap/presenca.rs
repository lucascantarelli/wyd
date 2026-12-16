//! Presença das sessões no mundo compartilhado do canal.
//!
//! Liga o caso de uso de sessão ao `MotorDoCanal` e ao `CheckpointPostgres` sem depender do fio:
//! a seleção cria a entidade no mundo e registra o alvo do checkpoint; o release grava, remove a
//! entidade do mundo e limpa os vínculos da sessão.

use std::collections::HashMap;
use std::sync::Mutex;

use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::{AccountId, CharacterId, EntityId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use crate::adaptador::saida::postgres::CheckpointPostgres;
use crate::bootstrap::composicao::MotorDoCanal;
use crate::porta::mundo::PresencaNoMundo;

/// Presença de sessões no mundo compartilhado do canal.
pub struct PresencaDoCanal {
    motor: MotorDoCanal,
    checkpoint: CheckpointPostgres,
    entidades: Mutex<HashMap<SessionId, EntityId>>,
}

impl PresencaDoCanal {
    /// Monta a presença sobre o motor e o checkpoint reais do canal.
    #[must_use]
    pub fn nova(motor: MotorDoCanal, checkpoint: CheckpointPostgres) -> Self {
        Self {
            motor,
            checkpoint,
            entidades: Mutex::new(HashMap::new()),
        }
    }

    fn entidade_da_sessao(&self, sessao: SessionId) -> Result<EntityId, String> {
        self.entidades
            .lock()
            .map_err(|_| String::from("registro de presença indisponível"))?
            .get(&sessao)
            .copied()
            .ok_or_else(|| format!("sessão {} sem entidade no mundo", sessao.get()))
    }
}

impl PresencaNoMundo for PresencaDoCanal {
    fn entrar(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String> {
        let id = self.motor.spawn(Entidade {
            posicao,
            ..Entidade::default()
        });
        if let Err(erro) = self.checkpoint.vincular(id, sessao, conta, personagem) {
            self.motor.despawn(id);
            return Err(erro);
        }
        let mut entidades = self
            .entidades
            .lock()
            .map_err(|_| String::from("registro de presença indisponível"))?;
        if let Some(anterior) = entidades.insert(sessao, id) {
            self.motor.despawn(anterior);
        }
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        let removida = self
            .entidades
            .lock()
            .ok()
            .and_then(|mut entidades| entidades.remove(&sessao));
        if let Some(id) = removida {
            self.motor.despawn(id);
        }
        self.checkpoint.limpar_sessao(sessao);
    }

    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        let id = self.entidade_da_sessao(sessao)?;
        self.motor.mover_para(id, destino)
    }
}

#[cfg(test)]
mod testes;
