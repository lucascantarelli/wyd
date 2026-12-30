//! Visibilidade de vida e posição no party (`RF-PTY-005`) sobre a sessão persistida.
//!
//! A regra de quem recebe fica em `GruposDeParty::outros_membros`; esta camada guarda o
//! último estado do membro e entrega pela porta `VisibilidadeDeParty`, sem payload de fio.

use std::sync::Arc;

use wyd_core::dominio::party::EstadoDoMembro;
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

use super::SessoesDoCanal;
use crate::porta::party::VisibilidadeDeParty;

impl SessoesDoCanal {
    /// Injeta a porta de entrega da visibilidade de party.
    #[must_use]
    pub fn com_visibilidade_de_party(mut self, porta: Arc<dyn VisibilidadeDeParty>) -> Self {
        self.visibilidade_party = Some(porta);
        self
    }

    /// Registra o estado visível do membro e o entrega aos outros membros do grupo.
    pub fn party_atualizar_estado(&self, sessao: SessionId, estado: EstadoDoMembro) {
        self.estados_party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sessao, estado);
        self.entregar_estado_de_party(sessao, &estado);
    }

    /// Entrega a quem entrou o estado dos membros atuais e ao grupo o estado de quem entrou.
    pub(in super::super) fn anunciar_entrada_no_party(&self, convidado: SessionId) {
        let Some(porta) = self.visibilidade_party.as_ref() else {
            return;
        };
        let membros = self.membros_da_party(convidado);
        let estados: Vec<(SessionId, EstadoDoMembro)> = {
            let estados = self
                .estados_party
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            membros
                .iter()
                .filter_map(|membro| estados.get(membro).map(|estado| (*membro, *estado)))
                .collect()
        };
        let estado_convidado = estados
            .iter()
            .find(|(membro, _)| *membro == convidado)
            .map(|(_, estado)| *estado);
        for (membro, estado) in &estados {
            if *membro == convidado {
                continue;
            }
            porta.entregar(*membro, convidado, estado);
            if let Some(estado_convidado) = estado_convidado {
                porta.entregar(convidado, *membro, &estado_convidado);
            }
        }
    }

    /// Remove o estado guardado de quem saiu do grupo ou desconectou.
    pub(in super::super) fn esquecer_estado_de_party(&self, sessao: SessionId) {
        self.estados_party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
    }

    /// Atualiza a posição visível do membro, quando o estado já foi registrado.
    pub(in super::super) fn atualizar_posicao_visivel(&self, sessao: SessionId, posicao: Ponto) {
        self.atualizar_estado_e_entregar(sessao, |estado| estado.posicao = posicao);
    }

    /// Atualiza o HP visível do membro, quando o estado já foi registrado.
    pub(in super::super) fn atualizar_vida_visivel(&self, sessao: SessionId, hp: i32) {
        self.atualizar_estado_e_entregar(sessao, |estado| estado.hp = hp);
    }

    fn atualizar_estado_e_entregar(
        &self,
        sessao: SessionId,
        mudar: impl FnOnce(&mut EstadoDoMembro),
    ) {
        let estado = {
            let mut estados = self
                .estados_party
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            estados.get_mut(&sessao).map(|estado| {
                mudar(estado);
                *estado
            })
        };
        if let Some(estado) = estado {
            self.entregar_estado_de_party(sessao, &estado);
        }
    }

    fn entregar_estado_de_party(&self, de: SessionId, estado: &EstadoDoMembro) {
        let Some(porta) = self.visibilidade_party.as_ref() else {
            return;
        };
        let destinatarios = {
            let party = self
                .party
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            party.outros_membros(de)
        };
        for para in destinatarios {
            porta.entregar(de, para, estado);
        }
    }
}
