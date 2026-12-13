//! SQL de `portal.person_session` para o gateway (`G3`).
//!
//! O `wyd-admin` é o dono da sessão revogável do portal: cria a linha no login, lê a sessão viva
//! (pessoa, papel e perfil em um só `SELECT`) e marca `revoked_at`. O instante sai como texto
//! RFC 3339 UTC, pelo mesmo `to_char` das outras leituras do crate.

use sqlx::PgPool;

/// Linha da sessão viva: identificador, dono, e-mail, papel, nome e validade.
pub type LinhaSessao = (i64, i64, String, String, Option<String>, String);

/// Linha da lista de sessões vivas de uma pessoa.
pub type LinhaLista = (i64, String, String, String, Option<String>);

/// Insere a sessão do login e devolve o identificador.
pub async fn inserir(
    pool: &PgPool,
    person_id: i64,
    token_hash: &str,
    ip: Option<&str>,
    user_agent: &str,
    expires_at: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO portal.person_session (person_id, token_hash, ip, user_agent, expires_at)
        VALUES ($1::bigint, $2, $3::inet, $4, $5::timestamptz)
        RETURNING id
        "#,
    )
    .bind(person_id)
    .bind(token_hash)
    .bind(ip)
    .bind(user_agent)
    .bind(expires_at)
    .fetch_one(pool)
    .await
}

/// Sessão viva pelo hash do token: assinatura já conferida, registro e pessoa ativa.
pub async fn ler(pool: &PgPool, token_hash: &str) -> Result<Option<LinhaSessao>, sqlx::Error> {
    sqlx::query_as::<_, LinhaSessao>(
        r#"
        SELECT s.id, s.person_id, p.email, p.role::text, pr.display_name,
               to_char(s.expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')
          FROM portal.person_session s
          JOIN portal.person p ON p.id = s.person_id
          LEFT JOIN portal.person_profile pr ON pr.person_id = p.id
         WHERE s.token_hash = $1
           AND s.revoked_at IS NULL
           AND s.expires_at > now()
           AND p.status = 'active'
        "#,
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

/// Renova `last_seen_at` só quando o último sinal tem mais de cinco minutos.
pub async fn tocar(pool: &PgPool, id: i64) -> Result<u64, sqlx::Error> {
    let resultado = sqlx::query(
        r#"
        UPDATE portal.person_session
           SET last_seen_at = now()
         WHERE id = $1
           AND last_seen_at < now() - interval '5 minutes'
           AND expires_at > now()
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(resultado.rows_affected())
}

/// Revoga pelo hash do token; devolve se havia sessão viva.
pub async fn revogar_hash(pool: &PgPool, token_hash: &str) -> Result<u64, sqlx::Error> {
    let resultado = sqlx::query(
        r#"
        UPDATE portal.person_session
           SET revoked_at = now()
         WHERE token_hash = $1
           AND revoked_at IS NULL
        "#,
    )
    .bind(token_hash)
    .execute(pool)
    .await?;
    Ok(resultado.rows_affected())
}

/// Sessões vivas da pessoa, da mais recente para a mais antiga.
pub async fn listar(pool: &PgPool, person_id: i64) -> Result<Vec<LinhaLista>, sqlx::Error> {
    sqlx::query_as::<_, LinhaLista>(
        r#"
        SELECT id,
               to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
               to_char(last_seen_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
               to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
               user_agent
          FROM portal.person_session
         WHERE person_id = $1
           AND revoked_at IS NULL
           AND expires_at > now()
         ORDER BY last_seen_at DESC
        "#,
    )
    .bind(person_id)
    .fetch_all(pool)
    .await
}

/// Revoga uma sessão da pessoa; `0` quando ela não existe ou já estava revogada.
pub async fn revogar(pool: &PgPool, person_id: i64, session_id: i64) -> Result<u64, sqlx::Error> {
    let resultado = sqlx::query(
        r#"
        UPDATE portal.person_session
           SET revoked_at = now()
         WHERE id = $1
           AND person_id = $2
           AND revoked_at IS NULL
        "#,
    )
    .bind(session_id)
    .bind(person_id)
    .execute(pool)
    .await?;
    Ok(resultado.rows_affected())
}

/// Revoga todas as sessões vivas da pessoa e devolve quantas caíram.
pub async fn revogar_todas(pool: &PgPool, person_id: i64) -> Result<u64, sqlx::Error> {
    let resultado = sqlx::query(
        r#"
        UPDATE portal.person_session
           SET revoked_at = now()
         WHERE person_id = $1
           AND revoked_at IS NULL
        "#,
    )
    .bind(person_id)
    .execute(pool)
    .await?;
    Ok(resultado.rows_affected())
}
