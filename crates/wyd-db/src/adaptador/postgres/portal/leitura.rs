//! Leitura do painel administrativo do portal (`G2`).
//!
//! São as consultas que a tela `/admin` faz: canais, trilha de auditoria, revisões de configuração,
//! contas, personagens, carteira e os contadores do painel. Nada aqui escreve.

use super::erro::ErroPortalSql;
use serde_json::Value;
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Canais de servidor, na ordem de grupo e canal.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn canais(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT group_id, channel, host, status_url, enabled, max_players,
                       maintenance, role, note, updated_at
                  FROM portal.v_server_channel ORDER BY group_id, channel) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Um canal pelo par grupo/canal.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn canal(pool: &PgPool, grupo: i16, canal: i16) -> Result<Option<Value>, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        SELECT row_to_json(t)::text FROM (
          SELECT group_id, channel, enabled, maintenance, max_players, role
            FROM portal.v_server_channel WHERE group_id = $1 AND channel = $2
        ) t
        "#,
    )
    .bind(grupo)
    .bind(canal)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    texto.map(super::valor_json).transpose()
}

/// Trilha de auditoria, da mais recente para a mais antiga.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn auditoria(pool: &PgPool, limite: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, occurred_at, actor_kind, actor_id, action, target, detail
                  FROM ops.audit_log ORDER BY id DESC LIMIT $1) t
        "#,
    )
    .bind(limite)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Revisões de configuração com as mudanças de cada uma.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn revisoes(pool: &PgPool, limite: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT r.id, r.author_kind, r.author_id, r.note, r.created_at, r.applied_at,
                   coalesce(json_agg(json_build_object('schema', c.target_schema,
                     'table', c.target_table, 'key', c.target_key,
                     'old', c.old_value, 'new', c.new_value))
                     FILTER (WHERE c.id IS NOT NULL), '[]'::json) AS changes
              FROM ops.config_revision r
              LEFT JOIN ops.config_change c ON c.revision_id = r.id
             GROUP BY r.id ORDER BY r.id DESC LIMIT $1
          ) t
        "#,
    )
    .bind(limite)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Contas de jogo com o e-mail da pessoa, das mais novas para as mais antigas.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn contas(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at,
                       p.email, p.id AS person_id
                  FROM portal.v_account a
                  JOIN portal.person p ON p.id = a.person_id
                 ORDER BY a.id DESC LIMIT 100) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Personagens de todas as contas, do mais novo para o mais antigo.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn personagens(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT c.id, c.name, c.class, c.level, c.tier, c.deleted_at, a.login
                  FROM portal.v_character c
                  JOIN portal.v_account a ON a.id = c.account_id
                 ORDER BY c.id DESC LIMIT 100) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Ficha administrativa da conta; sem hash, PIN, token nem sessão.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn conta_detalhe(pool: &PgPool, id: i64) -> Result<Option<Value>, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        SELECT row_to_json(t)::text FROM (
          SELECT id, slot, login, status, role, created_at, last_login_at
            FROM portal.v_account WHERE id = $1
        ) t
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    texto.map(super::valor_json).transpose()
}

/// Carteira de cada conta, da maior para a menor.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn economia(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT a.id, a.login, coalesce(w.coin, 0) AS coin,
                       (SELECT count(*)::int FROM portal.v_account_ledger l
                         WHERE l.account_id = a.id) AS ledger_rows
                  FROM portal.v_account a
                  LEFT JOIN portal.v_account_wallet w ON w.account_id = a.id
                 ORDER BY coalesce(w.coin, 0) DESC LIMIT 100) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}

/// Contadores do painel.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn painel(pool: &PgPool) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT row_to_json(t)::text FROM (
          SELECT (SELECT count(*)::int FROM portal.person) AS persons,
                 s.accounts, s.characters, s.online,
                 (SELECT count(*)::int FROM portal.market_listing
                   WHERE status = 'ativo') AS listings,
                 (SELECT count(*)::int FROM portal.market_dispute
                   WHERE state IN ('aberta','em_analise')) AS open_disputes
            FROM portal.v_admin_stats s
        ) t
        "#,
    )
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::valor_json(texto)
}
