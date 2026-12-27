//! Recarga do personagem em cena depois de conflito ou indisponibilidade transitória.
//!
//! Também alimenta os contadores e logs de CAS: `VersionConflict`, falha de
//! ressincronização e retentativa da operação por sessão.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use crate::infra::metricas_operacoes::OperacaoDeJogo;

use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;

/// Relê o personagem do banco e substitui moeda/inventário na cena quando a
/// persistência falha por conflito de versão ou indisponibilidade transitória.
///
/// A cena só é trocada depois de uma leitura bem-sucedida; falha de leitura fica
/// registrada sem mascarar o erro original da operação. Depois de qualquer falha
/// transitória, a sessão passa a contar a próxima tentativa como retentativa.
pub(crate) fn recarregar_apos_conflito(
    cena: &CentralDeCena,
    sessao: SessionId,
    conta: AccountId,
    sessoes: &SessoesDoCanal,
    personagem: CharacterId,
    erro: &ErroSessaoPersistida,
    operacao: OperacaoDeJogo,
) {
    let transitorio = matches!(
        erro,
        ErroSessaoPersistida::Persistencia(
            StoreError::VersionConflict | StoreError::Unavailable { retryable: true }
        )
    );
    if !transitorio {
        return;
    }
    let operacoes = cena.operacoes();
    if matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::VersionConflict)
    ) {
        operacoes.registrar_conflito(operacao);
        log(
            "warn",
            "login",
            &format!(
                "result=operacao_version_conflict sessao={} personagem={} operacao={}",
                sessao.get(),
                personagem.get(),
                operacao.nome()
            ),
        );
    }
    operacoes.marcar_retentativa(operacao, sessao.get());
    match sessoes.recarregar_personagem(conta, personagem) {
        Ok(Some(fresco)) => {
            if !cena.sincronizar_inventario(sessao, &fresco) {
                operacoes.registrar_falha_de_resync(operacao);
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=personagem_resync_ausente sessao={} personagem={} operacao={} motivo=sem_cena",
                        sessao.get(),
                        personagem.get(),
                        operacao.nome()
                    ),
                );
            }
        }
        Ok(None) => {
            operacoes.registrar_falha_de_resync(operacao);
            log(
                "warn",
                "login",
                &format!(
                    "result=personagem_resync_ausente sessao={} personagem={} operacao={} motivo=personagem_ausente",
                    sessao.get(),
                    personagem.get(),
                    operacao.nome()
                ),
            );
        }
        Err(erro_recarga) => {
            operacoes.registrar_falha_de_resync(operacao);
            log(
                "warn",
                "login",
                &format!(
                    "result=personagem_resync_recusado sessao={} personagem={} operacao={} motivo=persistencia erro={erro_recarga}",
                    sessao.get(),
                    personagem.get(),
                    operacao.nome()
                ),
            );
        }
    }
}

/// Conta e registra a retentativa quando a sessão tem uma pendente para a operação.
pub(crate) fn registrar_tentativa(
    cena: &CentralDeCena,
    sessao: SessionId,
    personagem: CharacterId,
    operacao: OperacaoDeJogo,
) {
    if cena.operacoes().registrar_tentativa(operacao, sessao.get()) {
        log(
            "info",
            "login",
            &format!(
                "result=operacao_retentativa sessao={} personagem={} operacao={}",
                sessao.get(),
                personagem.get(),
                operacao.nome()
            ),
        );
    }
}
