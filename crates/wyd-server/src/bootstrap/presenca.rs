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
use crate::dominio::cidade::{cidade_de_nascimento_em, spawn_de};
use crate::dominio::teleporte::Teleporte;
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
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&sessao)
            .copied()
            .ok_or_else(|| format!("sessão {} sem entidade no mundo", sessao.get()))
    }

    /// D5=T1: um passo/teleporte aceito dentro de uma cidade de nascimento atualiza a última
    /// cidade. Noatum (`4`, castelo) não é ponto de retorno e não substitui a cidade de origem.
    fn marcar_cidade(&self, sessao: SessionId, posicao: Ponto) {
        if let Some(cidade) = cidade_de_nascimento_em(posicao) {
            self.checkpoint.registrar_ultima_cidade(sessao, cidade);
        }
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
        let anterior = self
            .entidades
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sessao, id);
        if let Some(anterior) = anterior {
            self.motor.despawn(anterior);
            self.checkpoint.desvincular(anterior);
        }
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        let removida = self
            .entidades
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
        if let Some(id) = removida {
            self.motor.despawn(id);
            self.checkpoint.desvincular(id);
        }
        self.checkpoint.limpar_sessao(sessao);
    }

    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        let id = self.entidade_da_sessao(sessao)?;
        let posicao = self.motor.mover_para(id, destino)?;
        self.marcar_cidade(sessao, posicao);
        Ok(posicao)
    }

    fn mover_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, String> {
        let id = self.entidade_da_sessao(sessao)?;
        let posicao = self
            .motor
            .mover_para_com_velocidade(id, destino, velocidade)?;
        self.marcar_cidade(sessao, posicao);
        Ok(posicao)
    }

    fn posicao(&self, sessao: SessionId) -> Result<Ponto, String> {
        let id = self.entidade_da_sessao(sessao)?;
        self.motor.posicao(id)
    }

    fn ultima_cidade(&self, sessao: SessionId) -> Option<i16> {
        self.checkpoint.ultima_cidade(sessao)
    }

    fn registrar_ultima_cidade(&self, sessao: SessionId, cidade: Option<i16>) {
        if let Some(cidade) = cidade.filter(|&id| spawn_de(id).is_some()) {
            self.checkpoint.registrar_ultima_cidade(sessao, cidade);
        }
    }

    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String> {
        let id = self.entidade_da_sessao(sessao)?;
        let teleporte = self.motor.teleportar_para(id, destino)?;
        self.marcar_cidade(sessao, teleporte.destino);
        Ok(teleporte)
    }
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_retorno;
