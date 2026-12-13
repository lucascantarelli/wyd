//! Lance de leilão (`G4`): retenção do valor, superação do lance anterior e notificação.
//!
//! O valor do lance fica retido na carteira do licitante; quando outro lance supera, o anterior é
//! devolvido na mesma transação. Retry da mesma chave devolve o lance gravado.

use super::super::erro::ErroPortalSql;
use super::comum::{derivada, mover, notificar, MAX_LANCES_MINUTO};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Dá o lance e devolve `{bid_id, amount, reused}`.
///
/// # Errors
///
/// [`ErroPortalSql::Conflito`] quando o leilão fechou, o valor não supera o atual, o vendedor tenta
/// lance, o limite por minuto estoura ou o saldo não cobre o valor.
pub async fn dar_lance(
    pool: &PgPool,
    account_id: i64,
    listing_id: i64,
    amount: i64,
    chave: &str,
) -> Result<Value, ErroPortalSql> {
    let repetido: Option<(i64, i64)> = sqlx::query_as(
        "SELECT b.id, b.amount FROM portal.market_bid b
           JOIN portal.market_ledger l ON l.id = b.hold_ledger_id
          WHERE l.idempotency_key = $1",
    )
    .bind(derivada(chave, "hold"))
    .fetch_optional(pool)
    .await
    .map_err(sql)?;
    if let Some((id, valor)) = repetido {
        return Ok(json!({ "bid_id": id.to_string(), "amount": valor, "reused": true }));
    }

    let mut tx = pool.begin().await.map_err(sql)?;
    type LinhaAnuncio = (i64, i64, String, String, Option<String>, Option<i64>);
    let anuncio: Option<LinhaAnuncio> = sqlx::query_as(
        "SELECT seller_account_id, price, kind, status,
                    to_char(ends_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'),
                    current_bid_id
               FROM portal.market_listing WHERE id = $1 FOR UPDATE",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((vendedor, preco, kind, status, ends_at, lance_atual)) = anuncio else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if status != "ativo" || kind != "leilao" {
        return Err(ErroPortalSql::Conflito);
    }
    if vendedor == account_id {
        return Err(ErroPortalSql::Conflito);
    }
    if amount <= preco {
        return Err(ErroPortalSql::Conflito);
    }
    let instante = agora(pool).await?;
    if !ends_at.is_some_and(|texto| texto > instante) {
        return Err(ErroPortalSql::Conflito);
    }
    let maior: Option<i64> = sqlx::query_scalar(
        "SELECT amount FROM portal.market_bid
          WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    if maior.is_some_and(|valor| amount <= valor) {
        return Err(ErroPortalSql::Conflito);
    }
    let no_minuto: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portal.market_bid
          WHERE bidder_account_id = $1 AND created_at > now() - interval '1 minute'",
    )
    .bind(account_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    if no_minuto >= MAX_LANCES_MINUTO {
        return Err(ErroPortalSql::Conflito);
    }

    mover(
        &mut tx,
        account_id,
        -amount,
        "retencao_lance",
        &derivada(chave, "hold"),
        "anuncio",
        listing_id,
    )
    .await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_bid
           (listing_id, bidder_account_id, amount, status, hold_ledger_id)
         VALUES ($1, $2, $3, 'ativo',
                 (SELECT id FROM portal.market_ledger WHERE idempotency_key = $4))
         RETURNING id",
    )
    .bind(listing_id)
    .bind(account_id)
    .bind(amount)
    .bind(derivada(chave, "hold"))
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    if let Some(atual) = lance_atual {
        let anterior: Option<(i64, i64, i64)> = sqlx::query_as(
            "SELECT id, bidder_account_id, amount FROM portal.market_bid
              WHERE id = $1 FOR UPDATE",
        )
        .bind(atual)
        .fetch_optional(&mut *tx)
        .await
        .map_err(sql)?;
        if let Some((id_anterior, conta_anterior, valor_anterior)) = anterior {
            sqlx::query("UPDATE portal.market_bid SET status = 'superado' WHERE id = $1")
                .bind(id_anterior)
                .execute(&mut *tx)
                .await
                .map_err(sql)?;
            mover(
                &mut tx,
                conta_anterior,
                valor_anterior,
                "devolucao_lance",
                &derivada(chave, &format!("refund-{id_anterior}")),
                "anuncio",
                listing_id,
            )
            .await?;
            notificar(
                &mut tx,
                conta_anterior,
                "lance_superado",
                "anuncio",
                listing_id,
            )
            .await?;
        }
    }
    sqlx::query(
        "UPDATE portal.market_listing
            SET current_bid_id = $2, bid_count = bid_count + 1, updated_at = now()
          WHERE id = $1",
    )
    .bind(listing_id)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    notificar(&mut tx, vendedor, "lance_recebido", "anuncio", listing_id).await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({ "bid_id": id.to_string(), "amount": amount, "reused": false }))
}

/// Instante atual em RFC 3339 UTC (o prazo do leilão é comparado em texto).
async fn agora(pool: &PgPool) -> Result<String, ErroPortalSql> {
    sqlx::query_scalar(
        "SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')",
    )
    .fetch_one(pool)
    .await
    .map_err(sql)
}
