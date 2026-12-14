//! Auxiliares.
#[path = "auxi.rs"]
mod auxi;

use serde_json::json;
use sqlx::PgPool;
/// Resultado de uma moderação persistida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoModeracaoDb {
    /// A ação executou e foi auditada.
    Executada(ModeracaoCriada),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Estado da moderação devolvido na resposta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeracaoCriada {
    /// Conta alvo.
    pub account_id: i64,
    /// Estado após a ação.
    pub blocked: bool,
    /// Instante de bloqueio, quando houve.
    pub blocked_at: Option<String>,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

/// Erro da moderação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroModeracaoDb {
    /// Falha de banco.
    BancoIndisponivel,
    /// Conta não encontrada.
    ContaNaoEncontrada,
    /// Estado divergente (`expected_blocked`).
    EstadoDivergente,
    /// Motivo inválido.
    MotivoInvalido,
    /// Staff inválido.
    StaffInvalido,
    /// Mesma chave com corpo diferente.
    IdempotenciaReusada,
    /// Mesma chave ainda em execução.
    IdempotenciaEmExecucao,
    /// Falha inesperada.
    ErroInterno,
}

const CHAMADOR: &str = "portal";
const ROTA_MODERACAO: &str = "/accounts/{id}/moderation";
const ACAO_MODERACAO: &str = "admin.account.moderate";

/// Executa a moderação com idempotência, auditoria e rollback.
#[allow(clippy::too_many_arguments)]
pub async fn moderar(
    pool: &PgPool,
    conta_id: i64,
    staff_person_id: i64,
    blocked: bool,
    reason: Option<String>,
    expected_blocked: bool,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
) -> Result<ResultadoModeracaoDb, ErroModeracaoDb> {
    // import idempotencia helpers from adapter
    use crate::adaptador::postgres::idempotencia as idem;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroModeracaoDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroModeracaoDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroModeracaoDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroModeracaoDb::ErroInterno)?;

    let body_sha = auxi::hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_MODERACAO, chave, &body_sha)
        .await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoModeracaoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroModeracaoDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroModeracaoDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroModeracaoDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroModeracaoDb::ErroInterno);
        }
    }

    // persistir
    let persist = persistir::persistir_moderacao(
        &mut tx,
        conta_id,
        staff_person_id,
        blocked,
        reason.clone(),
        expected_blocked,
        trace_id,
    )
    .await;

    match persist {
        Ok((blocked, blocked_at, audit_id)) => {
            let corpo = json!({
                "account_id": conta_id,
                "blocked": blocked,
                "blocked_at": blocked_at,
                "audit_id": audit_id,
            })
            .to_string();
            if let Err(e) = idem::concluir_idempotencia(
                &mut tx,
                CHAMADOR,
                "POST",
                ROTA_MODERACAO,
                chave,
                200,
                &corpo,
                Some(audit_id),
            )
            .await
            {
                let _ = tx.rollback().await;
                return Err(match e {
                    idem::ErroIdempotenciaSql::BancoIndisponivel => {
                        ErroModeracaoDb::BancoIndisponivel
                    }
                    _ => ErroModeracaoDb::ErroInterno,
                });
            }
            tx.commit()
                .await
                .map_err(|_| ErroModeracaoDb::ErroInterno)?;
            Ok(ResultadoModeracaoDb::Executada(ModeracaoCriada {
                account_id: conta_id,
                blocked,
                blocked_at,
                audit_id,
            }))
        }
        Err(erro) => {
            let is_regra = matches!(
                erro,
                ErroModeracaoDb::ContaNaoEncontrada
                    | ErroModeracaoDb::EstadoDivergente
                    | ErroModeracaoDb::MotivoInvalido
                    | ErroModeracaoDb::StaffInvalido
            );
            if is_regra {
                let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_MODERACAO, chave)
                    .await;
                let _ = tx.commit().await;
                return Err(erro);
            }
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

mod persistir;
