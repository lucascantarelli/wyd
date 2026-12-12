//! Moderação de conta (`POST /accounts/{id}/moderation`).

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

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

fn constraint_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.constraint())
        .map(str::to_string)
}

fn map_sql(e: &sqlx::Error) -> ErroModeracaoDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroModeracaoDb::BancoIndisponivel,
        Some("23503") => ErroModeracaoDb::ContaNaoEncontrada,
        Some("23514") => ErroModeracaoDb::MotivoInvalido,
        Some("55P03") => ErroModeracaoDb::IdempotenciaEmExecucao,
        _ => ErroModeracaoDb::ErroInterno,
    }
}

fn hash_canonico(corpo: &str) -> String {
    // reuso simples: sha256 do corpo trim
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(corpo.trim().as_bytes());
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Executa a moderação com idempotência, auditoria e rollback.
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

    let body_sha = hash_canonico(corpo_json);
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
    let persist = persistir_moderacao(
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

async fn persistir_moderacao(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    conta_id: i64,
    staff_person_id: i64,
    blocked: bool,
    reason: Option<String>,
    expected_blocked: bool,
    trace_id: &str,
) -> Result<(bool, Option<String>, i64), ErroModeracaoDb> {
    // estado atual
    let atual: Option<bool> = sqlx::query_scalar(
        "SELECT blocked FROM game.account_moderation WHERE account_id = $1 FOR UPDATE",
    )
    .bind(conta_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    if atual.is_none() && expected_blocked {
        // conta existe?
        // savepoint conta
        sqlx::query("SAVEPOINT conta")
            .execute(&mut **tx)
            .await
            .map_err(|_| ErroModeracaoDb::ErroInterno)?;
        let inserir = sqlx::query(
            "INSERT INTO game.account_moderation (account_id) VALUES ($1) ON CONFLICT (account_id) DO NOTHING",
        )
        .bind(conta_id)
        .execute(&mut **tx)
        .await;
        let _ = sqlx::query("ROLLBACK TO SAVEPOINT conta")
            .execute(&mut **tx)
            .await;
        match inserir {
            Ok(_) => {}
            Err(e) => {
                if codigo_sql(&e).as_deref() == Some("23503") {
                    return Err(ErroModeracaoDb::ContaNaoEncontrada);
                }
                return Err(map_sql(&e));
            }
        }
    }

    let antes = atual.unwrap_or(false);
    if antes != expected_blocked {
        return Err(ErroModeracaoDb::EstadoDivergente);
    }

    // gravar bloqueio sob savepoint
    sqlx::query("SAVEPOINT moderacao")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroModeracaoDb::ErroInterno)?;

    let motivo = if blocked { reason.as_deref() } else { None };
    let staff_bloqueio = if blocked { Some(staff_person_id) } else { None };

    let gravado: Result<(bool, Option<String>), sqlx::Error> = sqlx::query_as(
        r#"
        INSERT INTO game.account_moderation
               (account_id, blocked, reason, blocked_by, blocked_at)
        VALUES ($1, $2, COALESCE($3, ''), $4,
                CASE WHEN $2 THEN now() ELSE NULL END)
        ON CONFLICT (account_id) DO UPDATE
           SET blocked = EXCLUDED.blocked,
               blocked_at = CASE WHEN EXCLUDED.blocked THEN now() ELSE NULL END,
               reason = CASE WHEN EXCLUDED.blocked
                             THEN EXCLUDED.reason
                             ELSE game.account_moderation.reason END,
               blocked_by = CASE WHEN EXCLUDED.blocked
                                 THEN EXCLUDED.blocked_by
                                 ELSE game.account_moderation.blocked_by END
        RETURNING blocked,
                  to_char(blocked_at AT TIME ZONE 'UTC',
                          'YYYY-MM-DD"T"HH24:MI:SS"Z"')
        "#,
    )
    .bind(conta_id)
    .bind(blocked)
    .bind(motivo)
    .bind(staff_bloqueio)
    .fetch_one(&mut **tx)
    .await;

    let (blocked_out, blocked_at) = match gravado {
        Ok(linha) => {
            sqlx::query("RELEASE SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroModeracaoDb::ErroInterno)?;
            linha
        }
        Err(erro) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await;
            let code = codigo_sql(&erro);
            if code.as_deref() == Some("23503") {
                let constraint = constraint_sql(&erro);
                match constraint.as_deref() {
                    Some("fk_account_moderation_account") => {
                        return Err(ErroModeracaoDb::ContaNaoEncontrada);
                    }
                    Some("fk_account_moderation_autor") => {
                        return Err(ErroModeracaoDb::StaffInvalido);
                    }
                    _ => return Err(ErroModeracaoDb::ErroInterno),
                }
            }
            return Err(map_sql(&erro));
        }
    };

    // auditar
    let detalhe = json!({
        "before": { "blocked": antes },
        "after": { "blocked": blocked_out },
        "trace_id": trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(staff_person_id)
    .bind(ACAO_MODERACAO)
    .bind(format!("account:{conta_id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    Ok((blocked_out, blocked_at, audit_id))
}
