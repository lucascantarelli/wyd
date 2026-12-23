//! Montagem da persistência do canal no bootstrap.
//!
//! Sem DSN o motor usa adaptadores em memória; com DSN, o pool é compartilhado entre sessão,
//! checkpoint e a sonda de prontidão, criado sem abrir TCP no boot.

use std::sync::Arc;

use crate::adaptador::entrada::cpsock;
use crate::adaptador::saida::postgres::checkpoint::CheckpointPostgres;
use crate::adaptador::saida::postgres::sessao::{url_do_ambiente, SessaoPostgres};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::bootstrap::presenca::PresencaDoCanal;
use crate::dominio::canal::{Canal, FeatureFlags, FEATURE_TELEPORTE_DEV};
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::infra::relogio::RelogioDeParedeSistema;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};
use crate::porta::conversa::ConversaNoCanal;
use crate::porta::mundo::PresencaNoMundo;

use super::composicao::MotorDoCanal;
use super::configuracao;

pub(super) struct PersistenciaDoProcesso {
    pub(super) motor: MotorDoCanal,
    pub(super) sessoes: Option<Arc<SessoesDoCanal>>,
    pub(super) banco: Option<Arc<SessaoPostgres>>,
}

pub(super) fn preparar_persistencia(
    canal: &Canal,
    flags: &FeatureFlags,
) -> Result<PersistenciaDoProcesso, String> {
    let ponte = if flags.is_enabled(FEATURE_TELEPORTE_DEV) {
        PonteDeTeleporte::DevOnly
    } else {
        PonteDeTeleporte::Desligada
    };
    let montada = montar_persistencia(canal, url_do_ambiente().as_deref(), ponte)?;
    Ok(PersistenciaDoProcesso {
        motor: montada.motor,
        sessoes: montada.sessoes,
        banco: montada.adaptador,
    })
}

struct PersistenciaMontada {
    motor: MotorDoCanal,
    sessoes: Option<Arc<SessoesDoCanal>>,
    adaptador: Option<Arc<SessaoPostgres>>,
    #[cfg(test)]
    checkpoint: Option<CheckpointPostgres>,
}

fn montar_persistencia(
    canal: &Canal,
    url: Option<&str>,
    ponte: PonteDeTeleporte,
) -> Result<PersistenciaMontada, String> {
    let Some(url) = url else {
        return Ok(PersistenciaMontada {
            motor: MotorDoCanal::do_canal(canal),
            sessoes: None,
            adaptador: None,
            #[cfg(test)]
            checkpoint: None,
        });
    };
    let adaptador = Arc::new(SessaoPostgres::abrir(url)?);
    let banco = Some(Arc::clone(&adaptador));
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&adaptador));
    #[cfg(test)]
    let checkpoint_teste = Some(checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let motor = MotorDoCanal::com_persistencia(canal, checkpoint.clone());
    let checkpoint_motor: Arc<dyn CheckpointDeSessao> = Arc::new(motor.clone());
    let presenca: Arc<dyn PresencaNoMundo> =
        Arc::new(PresencaDoCanal::nova(motor.clone(), checkpoint));
    let conversa: Arc<dyn ConversaNoCanal> = Arc::new(cpsock::CentralDeConversa::nova());
    let sessoes = Arc::new(
        SessoesDoCanal::com_checkpoint_e_relatorio(adaptador, *canal, checkpoint_motor, relatorio)
            .com_mundo(presenca)
            .com_conversa(conversa)
            .com_ponte_de_teleporte(ponte)
            .com_chave_de_troca(configuracao::chave_de_troca_do_ambiente())
            .com_papel_sobrescrito(configuracao::papel_sobrescrito_do_ambiente())
            .com_relogio(Arc::new(RelogioDeParedeSistema)),
    );
    Ok(PersistenciaMontada {
        motor,
        sessoes: Some(sessoes),
        adaptador: banco,
        #[cfg(test)]
        checkpoint: checkpoint_teste,
    })
}

#[cfg(test)]
mod testes;
