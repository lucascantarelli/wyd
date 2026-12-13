//! Cadastro, confirmação, tentativa de login e redefinição de senha (`G2`).
//!
//! O portal continua hasheando e conferindo a senha (Argon2 em Node); o gateway é o dono da linha
//! de `portal.person`, do token de uso único e da trilha `ops.login_attempt`. Toda escrita roda em
//! uma transação curta.

use super::erro::ErroPortalSql;
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Cria pessoa, perfil, consentimentos e o token de confirmação na mesma transação.
///
/// # Errors
///
/// [`ErroPortalSql::Conflito`] quando o e-mail já existe.
pub async fn registrar(
    pool: &PgPool,
    email: &str,
    password_hash: &str,
    display_name: &str,
    terms_version: &str,
    token_hash: &str,
    expires_at: &str,
) -> Result<i64, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash, status)
         VALUES ($1, $2, 'pending') RETURNING id",
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query("INSERT INTO portal.person_profile (person_id, display_name) VALUES ($1, $2)")
        .bind(id)
        .bind(display_name)
        .execute(&mut *tx)
        .await
        .map_err(sql)?;
    sqlx::query(
        "INSERT INTO portal.person_consent (person_id, kind, version)
         VALUES ($1, 'terms', $2), ($1, 'privacy', $2)",
    )
    .bind(id)
    .bind(terms_version)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    inserir_token(&mut tx, id, "email_verify", token_hash, expires_at).await?;
    tx.commit().await.map_err(sql)?;
    Ok(id)
}

/// Consome o token de confirmação e ativa a pessoa.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn confirmar_email(pool: &PgPool, token_hash: &str) -> Result<bool, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let pessoa: Option<i64> = sqlx::query_scalar(
        "UPDATE portal.person_token SET used_at = now()
          WHERE token_hash = $1 AND purpose = 'email_verify'
            AND used_at IS NULL AND expires_at > now()
          RETURNING person_id",
    )
    .bind(token_hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some(pessoa) = pessoa else {
        tx.rollback().await.map_err(sql)?;
        return Ok(false);
    };
    let mudou = sqlx::query(
        "UPDATE portal.person SET status = 'active', email_verified_at = now()
          WHERE id = $1 AND status = 'pending'",
    )
    .bind(pessoa)
    .execute(&mut *tx)
    .await
    .map_err(sql)?
    .rows_affected();
    tx.commit().await.map_err(sql)?;
    Ok(mudou == 1)
}

/// Grava a tentativa de login em `ops.login_attempt`.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn registrar_tentativa(
    pool: &PgPool,
    identifier_hash: &str,
    ip: Option<&str>,
    resultado: &str,
) -> Result<(), ErroPortalSql> {
    sqlx::query(
        "INSERT INTO ops.login_attempt (surface, identifier_hash, ip, result)
         VALUES ('portal', $1, $2::inet, $3)",
    )
    .bind(identifier_hash)
    .bind(ip)
    .bind(resultado)
    .execute(pool)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Pessoa pelo e-mail normalizado, com o hash que o portal confere.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn pessoa_por_email(pool: &PgPool, email: &str) -> Result<Option<Value>, ErroPortalSql> {
    type LinhaPessoa = (i64, String, String, String, String, i16, Option<String>);
    let linha: Option<LinhaPessoa> = sqlx::query_as(
        r#"
            SELECT id, email, password_hash, role::text AS role, status::text AS status,
                   failed_login_count,
                   to_char(locked_until AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')
                     AS locked_until
              FROM portal.person
             WHERE email_fold = lower(btrim($1))
            "#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    Ok(linha.map(
        |(id, email, password_hash, role, status, failed, locked_until)| {
            json!({
                "id": id,
                "email": email,
                "password_hash": password_hash,
                "role": role,
                "status": status,
                "failed_login_count": failed,
                "locked_until": locked_until,
            })
        },
    ))
}

/// Soma a falha e aplica o bloqueio no limite.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn falhar_login(
    pool: &PgPool,
    person_id: i64,
    limite: i32,
    minutos: i32,
) -> Result<(), ErroPortalSql> {
    sqlx::query(
        "UPDATE portal.person
            SET failed_login_count = failed_login_count + 1,
                locked_until = CASE
                  WHEN failed_login_count + 1 >= $2 THEN now() + make_interval(mins => $3)
                  ELSE locked_until
                END
          WHERE id = $1",
    )
    .bind(person_id)
    .bind(limite)
    .bind(minutos)
    .execute(pool)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Marca o login aceito: último acesso agora, falhas e bloqueio zerados.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn aceitar_login(pool: &PgPool, person_id: i64) -> Result<(), ErroPortalSql> {
    sqlx::query(
        "UPDATE portal.person
            SET last_login_at = now(), failed_login_count = 0, locked_until = NULL
          WHERE id = $1",
    )
    .bind(person_id)
    .execute(pool)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Emite o token de redefinição para a pessoa ativa; `false` quando o e-mail não existe.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn pedir_reset(
    pool: &PgPool,
    email: &str,
    token_hash: &str,
    expires_at: &str,
) -> Result<bool, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let pessoa: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM portal.person
          WHERE email_fold = lower(btrim($1)) AND status = 'active'",
    )
    .bind(email)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some(pessoa) = pessoa else {
        tx.rollback().await.map_err(sql)?;
        return Ok(false);
    };
    inserir_token(&mut tx, pessoa, "password_reset", token_hash, expires_at).await?;
    tx.commit().await.map_err(sql)?;
    Ok(true)
}

/// Consome o token de redefinição, troca a senha e revoga as sessões vivas.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn consumir_reset(
    pool: &PgPool,
    token_hash: &str,
    password_hash: &str,
) -> Result<bool, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let pessoa: Option<i64> = sqlx::query_scalar(
        "UPDATE portal.person_token SET used_at = now()
          WHERE token_hash = $1 AND purpose = 'password_reset'
            AND used_at IS NULL AND expires_at > now()
          RETURNING person_id",
    )
    .bind(token_hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some(pessoa) = pessoa else {
        tx.rollback().await.map_err(sql)?;
        return Ok(false);
    };
    sqlx::query(
        "UPDATE portal.person
            SET password_hash = $2, password_changed_at = now(),
                failed_login_count = 0, locked_until = NULL
          WHERE id = $1",
    )
    .bind(pessoa)
    .bind(password_hash)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query(
        "UPDATE portal.person_session SET revoked_at = now()
          WHERE person_id = $1 AND revoked_at IS NULL",
    )
    .bind(pessoa)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    tx.commit().await.map_err(sql)?;
    Ok(true)
}

/// Revoga o token vivo do propósito e grava o novo (um vivo por pessoa/propósito).
async fn inserir_token(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    person_id: i64,
    purpose: &str,
    token_hash: &str,
    expires_at: &str,
) -> Result<(), ErroPortalSql> {
    sqlx::query(
        "UPDATE portal.person_token SET used_at = now()
          WHERE person_id = $1 AND purpose = $2 AND used_at IS NULL",
    )
    .bind(person_id)
    .bind(purpose)
    .execute(&mut **tx)
    .await
    .map_err(sql)?;
    sqlx::query(
        "INSERT INTO portal.person_token (person_id, purpose, token_hash, expires_at)
         VALUES ($1, $2, $3, $4::timestamptz)",
    )
    .bind(person_id)
    .bind(purpose)
    .bind(token_hash)
    .bind(expires_at)
    .execute(&mut **tx)
    .await
    .map_err(sql)?;
    Ok(())
}
