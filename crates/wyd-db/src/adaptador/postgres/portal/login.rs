//! Login do portal (`G2`): tentativa, leitura da pessoa, falha e aceite.
//!
//! O portal confere a senha (Argon2 em Node) e o gateway é o dono da trilha
//! `ops.login_attempt` e do contador de falhas em `portal.person`.

use super::erro::ErroPortalSql;
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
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
