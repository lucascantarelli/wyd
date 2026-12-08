//! Persistência da moderação de conta (`game.account_moderation` + `ops.audit_log`).
//!
//! A escrita é uma fase só da transação de `Banco::moderar`: lê o estado com `FOR UPDATE`,
//! confere o `expected_blocked`, grava o bloqueio sob `SAVEPOINT` e audita o antes/depois. A
//! idempotência e o commit ficam com quem chamou.

use super::{codigo_sql, constraint_sql, PedidoModeracao};
use crate::acoes::moderacao::{ErroModeracao, RespostaModeracao};
use sqlx::{Postgres, Transaction};

const ACAO_MODERACAO: &str = "admin.account.moderate";

/// Upsert que grava o bloqueio e preserva motivo/autor quando a ação é desbloquear.
const UPSERT_MODERACAO: &str = r#"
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
        "#;

/// Grava o bloqueio e a auditoria, devolvendo a resposta da ação.
pub(super) async fn persistir(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoModeracao,
) -> Result<RespostaModeracao, ErroModeracao> {
    let antes = estado_atual(tx, pedido).await?;
    pedido.corpo.validar()?;
    let (blocked, blocked_at) = gravar_bloqueio(tx, pedido).await?;
    let audit_id = auditar(tx, pedido, antes, blocked).await?;
    Ok(RespostaModeracao {
        account_id: pedido.conta_id,
        blocked,
        blocked_at,
        audit_id: audit_id as u64,
    })
}

/// Estado antes da escrita, travado para o CAS; `expected_blocked` divergente reprova aqui.
async fn estado_atual(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoModeracao,
) -> Result<bool, ErroModeracao> {
    let atual: Option<bool> = sqlx::query_scalar(
        "SELECT blocked FROM game.account_moderation WHERE account_id = $1 FOR UPDATE",
    )
    .bind(pedido.conta_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql(&erro))?;

    if atual.is_none() && pedido.corpo.expected_blocked {
        // `expected_blocked=true` com linha ausente: distingue conta inexistente
        // (404 pela FK) de estado divergente (409) sem `SELECT` em `game.account`.
        if !conta_existe(tx, pedido.conta_id).await? {
            return Err(ErroModeracao::ContaNaoEncontrada);
        }
    }

    let antes = atual.unwrap_or(false);
    if antes != pedido.corpo.expected_blocked {
        return Err(ErroModeracao::EstadoDivergente);
    }
    Ok(antes)
}

/// Grava (ou atualiza) a linha de moderação sob `SAVEPOINT`, traduzindo a FK violada.
async fn gravar_bloqueio(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoModeracao,
) -> Result<(bool, Option<String>), ErroModeracao> {
    sqlx::query("SAVEPOINT moderacao")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroModeracao::ErroInterno)?;

    let motivo = if pedido.corpo.blocked {
        pedido.corpo.reason.as_deref()
    } else {
        None
    };
    let staff_bloqueio = if pedido.corpo.blocked {
        Some(pedido.staff_person_id)
    } else {
        None
    };

    let gravado = sqlx::query_as::<_, (bool, Option<String>)>(UPSERT_MODERACAO)
        .bind(pedido.conta_id)
        .bind(pedido.corpo.blocked)
        .bind(motivo)
        .bind(staff_bloqueio)
        .fetch_one(&mut **tx)
        .await;

    match gravado {
        Ok(linha) => {
            sqlx::query("RELEASE SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroModeracao::ErroInterno)?;
            Ok(linha)
        }
        Err(erro) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await;
            Err(erro_de_fk(&erro))
        }
    }
}

/// Violação de FK nomeada vira erro de contrato; o resto segue a tradução geral.
fn erro_de_fk(erro: &sqlx::Error) -> ErroModeracao {
    if codigo_sql(erro).as_deref() != Some("23503") {
        return erro_sql(erro);
    }
    match constraint_sql(erro).as_deref() {
        Some("fk_account_moderation_account") => ErroModeracao::ContaNaoEncontrada,
        Some("fk_account_moderation_autor") => ErroModeracao::StaffInvalido,
        _ => ErroModeracao::ErroInterno,
    }
}

/// Linha de auditoria da moderação, com o antes/depois e o `trace_id`.
async fn auditar(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoModeracao,
    antes: bool,
    blocked: bool,
) -> Result<i64, ErroModeracao> {
    let detalhe = serde_json::json!({
        "before": { "blocked": antes },
        "after": { "blocked": blocked },
        "trace_id": pedido.trace_id,
    })
    .to_string();
    sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.staff_person_id)
    .bind(ACAO_MODERACAO)
    .bind(format!("account:{}", pedido.conta_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql(&erro))
}

/// Confirma que a conta existe sem `SELECT` em `game.account`: a FK da linha de moderação decide.
async fn conta_existe(
    tx: &mut Transaction<'_, Postgres>,
    conta_id: i64,
) -> Result<bool, ErroModeracao> {
    sqlx::query("SAVEPOINT conta")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroModeracao::ErroInterno)?;
    let inserir = sqlx::query(
        "INSERT INTO game.account_moderation (account_id) VALUES ($1)
         ON CONFLICT (account_id) DO NOTHING",
    )
    .bind(conta_id)
    .execute(&mut **tx)
    .await;
    let _ = sqlx::query("ROLLBACK TO SAVEPOINT conta")
        .execute(&mut **tx)
        .await;
    match inserir {
        Ok(_) => Ok(true),
        Err(erro) if codigo_sql(&erro).as_deref() == Some("23503") => Ok(false),
        Err(erro) => Err(erro_sql(&erro)),
    }
}

/// Código SQL do erro do driver, quando houver.
fn erro_sql(erro: &sqlx::Error) -> ErroModeracao {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroModeracao::BancoIndisponivel,
        Some("23503") => ErroModeracao::ContaNaoEncontrada,
        Some("23514") => ErroModeracao::MotivoInvalido,
        Some("55P03") => ErroModeracao::IdempotenciaEmExecucao,
        _ => ErroModeracao::ErroInterno,
    }
}
