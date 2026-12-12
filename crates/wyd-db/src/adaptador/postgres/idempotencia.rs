//! SQL de `ops.idempotency_record` (idempotência do contrato C4).
//!
//! Helpers usados pelos agregados absorvidos do `wyd-admin`. O texto SQL não muda;
//! só muda de lugar.

use sqlx::{Postgres, Transaction};

/// Início da reserva da chave: `Executar` ou replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InicioSql {
    /// Execute a ação.
    Executar,
    /// Replay de ação concluída.
    Replay {
        /// Status HTTP gravado.
        status: i16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Falha dos helpers de idempotência.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroIdempotenciaSql {
    /// Chave reusada com corpo diferente.
    Reusada,
    /// Chave ainda em execução (`55P03`).
    EmExecucao,
    /// Banco indisponível.
    BancoIndisponivel,
    /// Falha interna.
    Interno,
}

/// Reserva a chave como `in_progress` sob savepoint; devolve `Executar` ou replay.
pub async fn iniciar_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    chamador: &str,
    metodo: &str,
    rota: &str,
    chave: &str,
    body_sha256: &str,
) -> Result<InicioSql, ErroIdempotenciaSql> {
    sqlx::query("SAVEPOINT idempotencia")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroIdempotenciaSql::Interno)?;

    let inserir = sqlx::query(
        r#"
        INSERT INTO ops.idempotency_record
               (caller, method, route, key, body_sha256, state)
        VALUES ($1, $2, $3, $4, $5, 'in_progress')
        "#,
    )
    .bind(chamador)
    .bind(metodo)
    .bind(rota)
    .bind(chave)
    .bind(body_sha256)
    .execute(&mut **tx)
    .await;

    match inserir {
        Ok(_) => {
            sqlx::query("RELEASE SAVEPOINT idempotencia")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroIdempotenciaSql::Interno)?;
            Ok(InicioSql::Executar)
        }
        Err(erro) => {
            let code = erro
                .as_database_error()
                .and_then(|e| e.code())
                .map(|c| c.into_owned());
            if code.as_deref() == Some("23505") {
                // chave repetida
                sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
                    .execute(&mut **tx)
                    .await
                    .map_err(|_| ErroIdempotenciaSql::Interno)?;
                // travar registro
                let linha: (String, Option<i16>, Option<String>, String) = sqlx::query_as(
                    r#"
                    SELECT state, status_code, response_body::text, body_sha256
                      FROM ops.idempotency_record
                     WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
                     FOR UPDATE
                    "#,
                )
                .bind(chamador)
                .bind(metodo)
                .bind(rota)
                .bind(chave)
                .fetch_one(&mut **tx)
                .await
                .map_err(|_| ErroIdempotenciaSql::Interno)?;
                let (estado, status, corpo, hash) = linha;
                if hash != body_sha256 {
                    return Err(ErroIdempotenciaSql::Reusada);
                }
                match estado.as_str() {
                    "completed" => Ok(InicioSql::Replay {
                        status: status.unwrap_or(200),
                        corpo: corpo.unwrap_or_else(|| "{}".to_string()),
                    }),
                    "failed" => {
                        // reabrir
                        sqlx::query(
                            r#"
                            UPDATE ops.idempotency_record
                               SET state = 'in_progress',
                                   status_code = NULL,
                                   response_body = NULL,
                                   closed_at = NULL
                             WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
                               AND state = 'failed'
                            "#,
                        )
                        .bind(chamador)
                        .bind(metodo)
                        .bind(rota)
                        .bind(chave)
                        .execute(&mut **tx)
                        .await
                        .map_err(|_| ErroIdempotenciaSql::Interno)?;
                        Ok(InicioSql::Executar)
                    }
                    _ => Err(ErroIdempotenciaSql::EmExecucao),
                }
            } else if code.as_deref() == Some("55P03") {
                sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
                    .execute(&mut **tx)
                    .await
                    .map_err(|_| ErroIdempotenciaSql::Interno)?;
                Err(ErroIdempotenciaSql::EmExecucao)
            } else {
                sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
                    .execute(&mut **tx)
                    .await
                    .map_err(|_| ErroIdempotenciaSql::Interno)?;
                // traduzir indisponível
                match code.as_deref() {
                    Some("42501") | Some("08000") | Some("08003") | Some("08006")
                    | Some("08001") | Some("57P01") => Err(ErroIdempotenciaSql::BancoIndisponivel),
                    _ => Err(ErroIdempotenciaSql::Interno),
                }
            }
        }
    }
}

/// Conclui a chave como `completed`.
#[allow(clippy::too_many_arguments)]
pub async fn concluir_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    chamador: &str,
    metodo: &str,
    rota: &str,
    chave: &str,
    status: u16,
    corpo: &str,
    audit_id: Option<i64>,
) -> Result<(), ErroIdempotenciaSql> {
    let linhas = sqlx::query(
        r#"
        UPDATE ops.idempotency_record
           SET state = 'completed',
               status_code = $5,
               response_body = $6::jsonb,
               audit_id = $7,
               closed_at = now()
         WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
           AND state = 'in_progress'
        "#,
    )
    .bind(chamador)
    .bind(metodo)
    .bind(rota)
    .bind(chave)
    .bind(status as i16)
    .bind(corpo)
    .bind(audit_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        let code = e
            .as_database_error()
            .and_then(|d| d.code())
            .map(|c| c.into_owned());
        match code.as_deref() {
            Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
            | Some("57P01") => ErroIdempotenciaSql::BancoIndisponivel,
            _ => ErroIdempotenciaSql::Interno,
        }
    })?
    .rows_affected();
    if linhas != 1 {
        return Err(ErroIdempotenciaSql::Interno);
    }
    Ok(())
}

/// Marca a chave como `failed`.
pub async fn falhar_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    chamador: &str,
    metodo: &str,
    rota: &str,
    chave: &str,
) -> Result<(), ErroIdempotenciaSql> {
    sqlx::query(
        r#"
        UPDATE ops.idempotency_record
           SET state = 'failed',
               status_code = NULL,
               response_body = NULL,
               closed_at = now()
         WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
           AND state = 'in_progress'
        "#,
    )
    .bind(chamador)
    .bind(metodo)
    .bind(rota)
    .bind(chave)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        let code = e
            .as_database_error()
            .and_then(|d| d.code())
            .map(|c| c.into_owned());
        match code.as_deref() {
            Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
            | Some("57P01") => ErroIdempotenciaSql::BancoIndisponivel,
            _ => ErroIdempotenciaSql::Interno,
        }
    })?;
    Ok(())
}

/// Consulta uma ação por chave (caller fixo).
pub async fn consultar_acao(
    pool: &sqlx::PgPool,
    chamador: &str,
    chave: &str,
) -> Result<Option<(String, Option<i16>, Option<String>)>, ErroIdempotenciaSql> {
    let linha = sqlx::query_as::<_, (String, Option<i16>, Option<String>)>(
        r#"
        SELECT state, status_code, response_body::text
          FROM ops.idempotency_record
         WHERE caller = $1
           AND key = $2
           AND state IN ('completed', 'failed')
         ORDER BY created_at DESC
         LIMIT 1
        "#,
    )
    .bind(chamador)
    .bind(chave)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        let code = e
            .as_database_error()
            .and_then(|d| d.code())
            .map(|c| c.into_owned());
        match code.as_deref() {
            Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
            | Some("57P01") => ErroIdempotenciaSql::BancoIndisponivel,
            _ => ErroIdempotenciaSql::Interno,
        }
    })?;
    Ok(linha)
}
