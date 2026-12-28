//! Guarda dos personagens mortos e reinserção após o `_MSG_Restart`.
//!
//! Ao morrer, a sessão sai da cena (`mapa`) e o resumo do corpo fica aqui até o `Restart`; o
//! respawn consome esse resumo e volta à cena pelo mesmo caminho da seleção (`registrar`).
//! Ordem de locks: a cena tranca `sessoes` antes de `mortos`; nenhum método daqui segura outro
//! lock enquanto usa `mortos`.

use std::collections::HashMap;
use std::sync::{Arc, MutexGuard, OnceLock};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::RemoveMob;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::renascimento::{respawn_automatico_vencido, TipoDeMorte};

use super::super::conexao::Escritor;
use super::super::selecao::client_id;
use super::fila::{FilaDeSaida, Quadro};
use super::CentralDeCena;

/// Resultado da tentativa de retirar o corpo para renascer.
pub(in crate::adaptador::entrada::cpsock) enum RetiradaDoMorto {
    /// Esta chamada venceu a corrida e pode renascer o corpo.
    Retirado(Box<Morto>),
    /// Outro caminho já está renascendo o mesmo morto.
    Renascendo,
    /// O personagem não estava morto (vivo ou fora da cena).
    Ausente,
}

/// Sinaliza que a gravação de HP 0 do ataque terminou, para o respawn não gravar HP 2 antes.
pub(super) type PendenciaDeHp0 = OnceLock<()>;

pub(super) fn hp0_pendente() -> Arc<PendenciaDeHp0> {
    Arc::new(PendenciaDeHp0::new())
}

fn hp0_concluida() -> Arc<PendenciaDeHp0> {
    let pendencia = PendenciaDeHp0::new();
    let _ = pendencia.set(());
    Arc::new(pendencia)
}

/// Corpo retirado da cena; a fila antiga guarda o ack pendente de `RemoveMob::DEATH`.
pub(in crate::adaptador::entrada::cpsock) struct Morto {
    pub(in crate::adaptador::entrada::cpsock) personagem: PersonagemResumo,
    pub(in crate::adaptador::entrada::cpsock) tipo_morte: TipoDeMorte,
    pub(in crate::adaptador::entrada::cpsock) escritor: Escritor,
    pub(super) ack: Option<FilaDeSaida>,
    pub(super) hp0: Arc<PendenciaDeHp0>,
    pub(in crate::adaptador::entrada::cpsock) morto_em: i64,
    /// `cp` anterior à recuperação PvP; a penalidade de EXP usa esse valor.
    pub(in crate::adaptador::entrada::cpsock) cp_penalidade: i16,
}

fn enviar_ack(sessao: SessionId, fila: &FilaDeSaida) {
    fila.enviar(vec![Quadro::Remover {
        id: client_id(sessao),
        tipo: RemoveMob::DEATH,
    }]);
}

impl CentralDeCena {
    /// Tranca o registro de mortos (sempre depois do lock da cena, quando houver).
    pub(in crate::adaptador::entrada::cpsock) fn trancar_mortos(
        &self,
    ) -> MutexGuard<'_, HashMap<SessionId, Morto>> {
        self.mortos
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Envia o ack de morte ao próprio morto depois que o HP 0 foi persistido e libera o respawn.
    pub(in crate::adaptador::entrada::cpsock) fn enviar_ack_de_morte(&self, sessao: SessionId) {
        let (ack, hp0) = {
            let mut registro = self.trancar_mortos();
            let Some(morto) = registro.get_mut(&sessao) else {
                return;
            };
            (morto.ack.take(), Arc::clone(&morto.hp0))
        };
        if let Some(fila) = ack {
            enviar_ack(sessao, &fila);
            let _ = fila.confirmar().recv();
        }
        let _ = hp0.set(());
    }

    /// Retira o personagem morto do registro ao renascer, depois de esperar o HP 0 persistido.
    ///
    /// A reivindicação por `renascendo` é atômica: o `Restart` manual e o watchdog de 180 s
    /// disputam o mesmo corpo, mas só o vencedor recebe [`RetiradaDoMorto::Retirado`] e envia
    /// as respostas do renascimento.
    pub(in crate::adaptador::entrada::cpsock) fn retirar_morto(
        &self,
        sessao: SessionId,
    ) -> RetiradaDoMorto {
        {
            let mut marcando = self
                .renascendo
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !marcando.insert(sessao) {
                return RetiradaDoMorto::Renascendo;
            }
        }
        let hp0 = {
            let registro = self.trancar_mortos();
            match registro.get(&sessao) {
                Some(morto) => Arc::clone(&morto.hp0),
                None => {
                    self.limpar_renascendo(sessao);
                    return RetiradaDoMorto::Ausente;
                }
            }
        };
        #[cfg(test)]
        if hp0.get().is_none() {
            self.avisar_espera_hp0(sessao);
        }
        hp0.wait();
        match self.trancar_mortos().remove(&sessao) {
            Some(morto) => RetiradaDoMorto::Retirado(Box::new(morto)),
            None => {
                self.limpar_renascendo(sessao);
                RetiradaDoMorto::Ausente
            }
        }
    }

    /// `true` enquanto o corpo está morto ou em renascimento; o timeout ocioso é adiado.
    pub(in crate::adaptador::entrada::cpsock) fn esta_morto(&self, sessao: SessionId) -> bool {
        self.renascendo
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&sessao)
            || self.trancar_mortos().contains_key(&sessao)
    }

    fn limpar_renascendo(&self, sessao: SessionId) {
        self.renascendo
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
    }

    /// Persiste o HP mais novo do alvo sob a trava da cena.
    ///
    /// Dois ataques simultâneos podem resolver o HP em ordem diferente da gravação no
    /// banco; reler o HP corrente depois de obter a trava impede que uma gravação
    /// atrasada sobrescreva o valor mais novo. Alvo fora da cena e dos mortos é ignorado.
    pub(crate) fn persistir_hp_do_alvo(
        &self,
        sessoes: &SessoesDoCanal,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Option<Result<(), ErroSessaoPersistida>> {
        let _turno = self
            .persistencia_hp
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let hp = match self.trancar().get(&sessao) {
            Some(item) => item.personagem.hp,
            None => self
                .trancar_mortos()
                .get(&sessao)
                .map(|morto| morto.personagem.hp)?,
        };
        Some(sessoes.persistir_hp(sessao, conta, personagem, hp))
    }

    /// Sessões mortas cujo prazo de respawn automático já venceu no relógio da cena.
    pub(in crate::adaptador::entrada::cpsock) fn mortos_vencidos(
        &self,
        agora_segundos: i64,
    ) -> Vec<SessionId> {
        self.trancar_mortos()
            .iter()
            .filter(|(_, morto)| respawn_automatico_vencido(morto.morto_em, agora_segundos))
            .map(|(sessao, _)| *sessao)
            .collect()
    }

    /// Devolve o corpo ao registro quando a persistência do respawn falha sem commit.
    pub(in crate::adaptador::entrada::cpsock) fn devolver_morto(
        &self,
        sessao: SessionId,
        mut morto: Morto,
    ) {
        morto.ack = None;
        morto.hp0 = hp0_concluida();
        self.trancar_mortos().insert(sessao, morto);
        self.limpar_renascendo(sessao);
    }

    /// Remove o registro do morto quando a conexão termina sem respawn.
    pub(in crate::adaptador::entrada::cpsock) fn esquecer_morto(&self, sessao: SessionId) {
        self.trancar_mortos().remove(&sessao);
        self.limpar_renascendo(sessao);
    }

    #[cfg(test)]
    pub(crate) fn observar_espera_hp0(&self) -> std::sync::mpsc::Receiver<SessionId> {
        let (aviso, espera) = std::sync::mpsc::channel();
        *self
            .espera_hp0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(aviso);
        espera
    }

    #[cfg(test)]
    fn avisar_espera_hp0(&self, sessao: SessionId) {
        let aviso = self
            .espera_hp0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(aviso) = aviso {
            let _ = aviso.send(sessao);
        }
    }

    #[cfg(test)]
    pub(crate) fn observar_renovacao_ociosidade(&self) -> std::sync::mpsc::Receiver<SessionId> {
        let (aviso, espera) = std::sync::mpsc::channel();
        *self
            .espera_renovacao
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(aviso);
        espera
    }

    #[cfg(test)]
    pub(crate) fn avisar_renovacao_ociosidade(&self, sessao: SessionId) {
        let aviso = self
            .espera_renovacao
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(aviso) = aviso {
            let _ = aviso.send(sessao);
        }
    }

    #[cfg(test)]
    pub(crate) fn observar_ataque_resolvido(&self) -> std::sync::mpsc::Receiver<SessionId> {
        let (aviso, espera) = std::sync::mpsc::channel();
        *self
            .observacao_ataque
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(aviso);
        espera
    }

    #[cfg(test)]
    pub(crate) fn avisar_ataque_resolvido(&self, sessao: SessionId) {
        let aviso = self
            .observacao_ataque
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(aviso) = aviso {
            let _ = aviso.send(sessao);
        }
    }
}
