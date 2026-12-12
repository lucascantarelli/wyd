use super::ErroModeracaoDb;
use serde_json::json;

pub(crate) async fn persistir_moderacao(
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
    .map_err(|e| super::auxi::map_sql(&e))?;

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
                if super::auxi::codigo_sql(&e).as_deref() == Some("23503") {
                    return Err(ErroModeracaoDb::ContaNaoEncontrada);
                }
                return Err(super::auxi::map_sql(&e));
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
            let code = super::auxi::codigo_sql(&erro);
            if code.as_deref() == Some("23503") {
                let constraint = super::auxi::constraint_sql(&erro);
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
            return Err(super::auxi::map_sql(&erro));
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
    .bind(super::ACAO_MODERACAO)
    .bind(format!("account:{conta_id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| super::auxi::map_sql(&e))?;

    Ok((blocked_out, blocked_at, audit_id))
}
