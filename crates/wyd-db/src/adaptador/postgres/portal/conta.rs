//! Conta de jogo, consentimento e segundo fator (`G2`).
//!
//! O portal lê as views `portal.v_account` e `portal.v_character` e é o dono do histórico de
//! consentimento e do passo TOTP usado. A escrita de `game.account` continua na rota C4.

use super::erro::ErroPortalSql;
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Contas de jogo da pessoa, com os personagens visíveis de cada uma.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn contas_de_jogo(pool: &PgPool, person_id: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at,
                   coalesce(json_agg(json_build_object('id', c.id, 'name', c.name,
                     'level', c.level, 'class', c.class) ORDER BY c.slot)
                     FILTER (WHERE c.id IS NOT NULL AND c.deleted_at IS NULL), '[]'::json)
                     AS characters
              FROM portal.v_account a
              LEFT JOIN portal.v_character c ON c.account_id = a.id
             WHERE a.person_id = $1
             GROUP BY a.id, a.slot, a.login, a.status, a.role, a.created_at
             ORDER BY a.slot
          ) t
        "#,
    )
    .bind(person_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Conta pedida da pessoa ou, sem `account_id`, a de menor slot.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn conta_da_pessoa(
    pool: &PgPool,
    person_id: i64,
    account_id: Option<i64>,
) -> Result<Option<i64>, ErroPortalSql> {
    sqlx::query_scalar(
        "SELECT id FROM portal.v_account
          WHERE person_id = $1 AND status = 'active'
            AND ($2::bigint IS NULL OR id = $2)
          ORDER BY slot LIMIT 1",
    )
    .bind(person_id)
    .bind(account_id)
    .fetch_optional(pool)
    .await
    .map_err(sql)
}

/// Histórico de consentimento da pessoa.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn consentimentos(pool: &PgPool, person_id: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT kind, version, granted_at, revoked_at
              FROM portal.person_consent
             WHERE person_id = $1
             ORDER BY granted_at DESC, kind
          ) t
        "#,
    )
    .bind(person_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Grava a versão nova do consentimento; `false` quando ela já estava viva.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn aceitar_consentimento(
    pool: &PgPool,
    person_id: i64,
    kind: &str,
    version: &str,
) -> Result<bool, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let viva: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM portal.person_consent
          WHERE person_id = $1 AND kind = $2 AND version = $3 AND revoked_at IS NULL",
    )
    .bind(person_id)
    .bind(kind)
    .bind(version)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    if viva.is_some() {
        tx.rollback().await.map_err(sql)?;
        return Ok(false);
    }
    // Uma versão viva por tipo: aceitar a nova revoga a anterior na mesma transação.
    sqlx::query(
        "UPDATE portal.person_consent SET revoked_at = now()
          WHERE person_id = $1 AND kind = $2 AND revoked_at IS NULL",
    )
    .bind(person_id)
    .bind(kind)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query("INSERT INTO portal.person_consent (person_id, kind, version) VALUES ($1, $2, $3)")
        .bind(person_id)
        .bind(kind)
        .bind(version)
        .execute(&mut *tx)
        .await
        .map_err(sql)?;
    tx.commit().await.map_err(sql)?;
    Ok(true)
}

/// Autenticador TOTP confirmado da pessoa.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn autenticador(pool: &PgPool, person_id: i64) -> Result<Option<Value>, ErroPortalSql> {
    let linha: Option<(i64, String, Option<i64>)> = sqlx::query_as(
        "SELECT id, encode(secret_encrypted, 'base64'), last_used_step
           FROM portal.person_authenticator
          WHERE person_id = $1 AND kind = 'totp'
            AND revoked_at IS NULL AND confirmed_at IS NOT NULL",
    )
    .bind(person_id)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    Ok(linha.map(|(id, segredo, passo)| {
        json!({ "id": id, "secret_base64": segredo, "last_used_step": passo })
    }))
}

/// Grava o passo TOTP aceito, para o mesmo código não valer duas vezes.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn marcar_passo(
    pool: &PgPool,
    authenticator_id: i64,
    step: i64,
) -> Result<(), ErroPortalSql> {
    sqlx::query("UPDATE portal.person_authenticator SET last_used_step = $2 WHERE id = $1")
        .bind(authenticator_id)
        .bind(step)
        .execute(pool)
        .await
        .map_err(sql)?;
    Ok(())
}
