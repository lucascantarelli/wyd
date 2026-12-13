//! CMS do portal no gateway (`G2`): notícia, guia e release do launcher.
//!
//! O portal publica pelo gateway; a leitura pública continua nas rotas `G1`. Toda escrita devolve a
//! linha alterada em JSON, para a tela não precisar de uma segunda leitura.

use super::erro::ErroPortalSql;
use serde_json::Value;
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Todas as notícias, das mais recentes para as mais antigas.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn listar_noticias(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, slug, title, status, pinned, published_at, updated_at
                  FROM portal.news ORDER BY updated_at DESC LIMIT 100) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Publica ou volta a notícia para rascunho; `None` quando ela não existe.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn publicar_noticia(
    pool: &PgPool,
    id: i64,
    publicar: bool,
) -> Result<Option<Value>, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        WITH alterada AS (
          UPDATE portal.news
             SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
                 published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
                 pinned = CASE WHEN $2 THEN pinned ELSE false END,
                 updated_at = now()
           WHERE id = $1 AND status <> 'archived'
          RETURNING id, slug, status, published_at
        )
        SELECT row_to_json(alterada)::text FROM alterada
        "#,
    )
    .bind(id)
    .bind(publicar)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    texto.map(super::valor_json).transpose()
}

/// Todos os guias, dos mais recentes para os mais antigos.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn listar_guias(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, slug, category, title, status, published_at, updated_at
                  FROM portal.guide ORDER BY updated_at DESC LIMIT 100) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Publica ou volta o guia para rascunho; `None` quando ele não existe.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn publicar_guia(
    pool: &PgPool,
    id: i64,
    publicar: bool,
) -> Result<Option<Value>, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        WITH alterado AS (
          UPDATE portal.guide
             SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
                 published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
                 updated_at = now()
           WHERE id = $1 AND status <> 'archived'
          RETURNING id, slug, status, published_at
        )
        SELECT row_to_json(alterado)::text FROM alterado
        "#,
    )
    .bind(id)
    .bind(publicar)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    texto.map(super::valor_json).transpose()
}

/// Releases do launcher, da mais recente para a mais antiga.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn listar_releases(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, channel, version, manifest_url, manifest_sha256, status,
                       released_at, revoked_at
                  FROM portal.launcher_release ORDER BY created_at DESC LIMIT 50) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Publica a release e revoga as outras do mesmo canal na mesma transação.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn publicar_release(
    pool: &PgPool,
    channel: &str,
    version: &str,
    manifest_url: &str,
    manifest_sha256: &str,
    notes_md: &str,
    person_id: i64,
) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    sqlx::query(
        "UPDATE portal.launcher_release SET status = 'revoked', revoked_at = now()
          WHERE channel = $1 AND status = 'published' AND version <> $2",
    )
    .bind(channel)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    let existente: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM portal.launcher_release WHERE channel = $1 AND version = $2",
    )
    .bind(channel)
    .bind(version)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let texto: String = if let Some(id) = existente {
        sqlx::query_scalar(
            r#"
            WITH alterada AS (
              UPDATE portal.launcher_release
                 SET manifest_url = $3, manifest_sha256 = $4, notes_md = $5,
                     status = 'published', released_at = now(), revoked_at = NULL,
                     published_by_person_id = $6, updated_at = now()
               WHERE id = $1 AND channel = $2
              RETURNING id, version, channel, status
            )
            SELECT row_to_json(alterada)::text FROM alterada
            "#,
        )
        .bind(id)
        .bind(channel)
        .bind(manifest_url)
        .bind(manifest_sha256)
        .bind(notes_md)
        .bind(person_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(sql)?
    } else {
        sqlx::query_scalar(
            r#"
            WITH nova AS (
              INSERT INTO portal.launcher_release
                (channel, version, manifest_url, manifest_sha256, notes_md, status,
                 released_at, published_by_person_id)
              VALUES ($1, $2, $3, $4, $5, 'published', now(), $6)
              RETURNING id, version, channel, status
            )
            SELECT row_to_json(nova)::text FROM nova
            "#,
        )
        .bind(channel)
        .bind(version)
        .bind(manifest_url)
        .bind(manifest_sha256)
        .bind(notes_md)
        .bind(person_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(sql)?
    };
    tx.commit().await.map_err(sql)?;
    super::valor_json(texto)
}
