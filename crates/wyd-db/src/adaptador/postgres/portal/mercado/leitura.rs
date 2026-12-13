//! Leitura do mercado no gateway (`G4`): listagem, ficha, carteira, reputação, notificação e disputa.

use super::super::erro::ErroPortalSql;
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Anúncios ativos, com filtro de tipo, busca por nome e ordenação.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn listar(
    pool: &PgPool,
    kind: Option<&str>,
    q: Option<&str>,
    sort: Option<&str>,
) -> Result<Value, ErroPortalSql> {
    let busca = q.map(|termo| format!("%{termo}%"));
    let ordem = sort.unwrap_or("recentes");
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT l.id, l.kind, l.item_index, l.qty, l.refine, l.ancient, l.price,
                   l.buyout_price, l.fee_bps, l.ends_at, l.status, l.bid_count, l.created_at,
                   s.name AS item_name, s.grade, s.effect_names, s.stat_source
              FROM portal.market_listing l
              LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
             WHERE l.status = 'ativo'
               AND ($1::text IS NULL OR l.kind = $1)
               AND ($2::text IS NULL OR s.name ILIKE $2)
             ORDER BY
               CASE WHEN $3 = 'preco' THEN l.price END ASC NULLS LAST,
               CASE WHEN $3 = 'preco_desc' THEN l.price END DESC NULLS LAST,
               CASE WHEN $3 = 'termina' THEN l.ends_at END ASC NULLS LAST,
               l.created_at DESC
             LIMIT 100
          ) t
        "#,
    )
    .bind(kind)
    .bind(busca)
    .bind(ordem)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::super::valor_json(texto)
}

/// Ficha completa de um anúncio; `None` quando o id não existe.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn carregar(pool: &PgPool, id: i64) -> Result<Option<Value>, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        SELECT row_to_json(t)::text FROM (
          SELECT l.*, s.name AS item_name, s.grade, s.effect_names, s.stat_source
            FROM portal.market_listing l
            LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
           WHERE l.id = $1
        ) t
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    texto.map(super::super::valor_json).transpose()
}

/// Anúncios da conta vendedora.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn meus(pool: &PgPool, account_id: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, kind, item_index, price, status, escrow_ref, ends_at, created_at
                  FROM portal.market_listing
                 WHERE seller_account_id = $1 ORDER BY created_at DESC) t
        "#,
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::super::valor_json(texto)
}

/// Placar de reputação da conta.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn reputacao(pool: &PgPool, account_id: i64) -> Result<Value, ErroPortalSql> {
    let texto: Option<String> = sqlx::query_scalar(
        r#"
        SELECT row_to_json(t)::text FROM (
          SELECT sales_completed, sales_disputed, disputes_lost, rating_sum, rating_count,
                 CASE WHEN rating_count > 0
                   THEN round(rating_sum::numeric / rating_count, 2) ELSE NULL END AS average
            FROM portal.market_reputation WHERE account_id = $1
        ) t
        "#,
    )
    .bind(account_id)
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    Ok(texto
        .map(super::super::valor_json)
        .transpose()?
        .unwrap_or_else(|| {
            json!({
                "sales_completed": 0, "sales_disputed": 0, "disputes_lost": 0,
                "rating_sum": 0, "rating_count": 0, "average": Value::Null,
            })
        }))
}

/// Notificações da conta e quantas estão sem leitura.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn notificacoes(pool: &PgPool, account_id: i64) -> Result<(Value, i64), ErroPortalSql> {
    let itens: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT n.id, n.kind, n.ref_kind, n.ref_id, n.read_at, n.created_at,
                   coalesce(an_item.name, tx_item.name, dp_item.name) AS item_name,
                   coalesce(an.price, tx.price_gross, dp_tx.price_gross)::text AS amount
              FROM portal.market_notification n
              LEFT JOIN portal.market_listing an
                     ON n.ref_kind = 'anuncio' AND an.id = n.ref_id
              LEFT JOIN content.v_item_sheet an_item ON an_item.item_index = an.item_index
              LEFT JOIN portal.market_transaction tx
                     ON n.ref_kind = 'transacao' AND tx.id = n.ref_id
              LEFT JOIN portal.market_listing tx_listing ON tx_listing.id = tx.listing_id
              LEFT JOIN content.v_item_sheet tx_item ON tx_item.item_index = tx_listing.item_index
              LEFT JOIN portal.market_dispute dp
                     ON n.ref_kind = 'disputa' AND dp.id = n.ref_id
              LEFT JOIN portal.market_transaction dp_tx ON dp_tx.id = dp.transaction_id
              LEFT JOIN portal.market_listing dp_listing ON dp_listing.id = dp_tx.listing_id
              LEFT JOIN content.v_item_sheet dp_item ON dp_item.item_index = dp_listing.item_index
             WHERE n.account_id = $1
             ORDER BY n.created_at DESC LIMIT 100
          ) t
        "#,
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    let nao_lidas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portal.market_notification
          WHERE account_id = $1 AND read_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    Ok((super::super::valor_json(itens)?, nao_lidas))
}

/// Disputas da conta ou, sem conta, todas.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn disputas(pool: &PgPool, account_id: Option<i64>) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (
            SELECT d.id, d.transaction_id, d.reason_code, d.state, d.resolution, d.created_at,
                   d.opened_by_account_id, t.price_gross
              FROM portal.market_dispute d
              JOIN portal.market_transaction t ON t.id = d.transaction_id
             WHERE $1::bigint IS NULL OR $1 IN (t.buyer_account_id, t.seller_account_id)
             ORDER BY d.created_at DESC
          ) t
        "#,
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::super::valor_json(texto)
}

/// Carteira da conta: saldo, moeda e soma do ledger.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn carteira(pool: &PgPool, account_id: i64) -> Result<Value, ErroPortalSql> {
    let linha: (String, String, String) = sqlx::query_as(
        r#"
        SELECT coalesce(w.balance, 0)::text,
               coalesce(w.currency, 'portal_credit'),
               coalesce((SELECT sum(l.amount) FROM portal.market_ledger l
                          WHERE l.account_id = $1), 0)::text
          FROM (SELECT $1::bigint AS account_id) a
          LEFT JOIN portal.market_wallet w ON w.account_id = a.account_id
        "#,
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    Ok(json!({
        "account_id": account_id.to_string(),
        "balance": linha.0,
        "currency": linha.1,
        "ledger_sum": linha.2,
    }))
}

/// Últimos lançamentos da conta.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn extrato(pool: &PgPool, account_id: i64, limite: i64) -> Result<Value, ErroPortalSql> {
    let texto: String = sqlx::query_scalar(
        r#"
        SELECT coalesce(json_agg(row_to_json(t)), '[]'::json)::text
          FROM (SELECT id, kind, amount, balance_after, ref_kind, ref_id, created_at
                  FROM portal.market_ledger
                 WHERE account_id = $1 ORDER BY created_at DESC, id DESC LIMIT $2) t
        "#,
    )
    .bind(account_id)
    .bind(limite)
    .fetch_one(pool)
    .await
    .map_err(sql)?;
    super::super::valor_json(texto)
}
