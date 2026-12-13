//! Avaliação e notificação do mercado (`G4`).
//!
//! Uma avaliação por transação, feita pelo comprador. Ocultar ajusta o placar de reputação na mesma
//! transação. A leitura de notificação é do dono da conta.

use super::super::erro::ErroPortalSql;
use super::comum::notificar;
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Avalia a transação e devolve `{id}`.
///
/// # Errors
///
/// [`ErroPortalSql::NaoEncontrado`] quando a transação não existe; [`ErroPortalSql::Conflito`] quando
/// quem avalia não é o comprador ou já avaliou.
pub async fn avaliar(
    pool: &PgPool,
    account_id: i64,
    transaction_id: i64,
    rating: i16,
    comment: Option<&str>,
) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let transacao: Option<(i64, i64)> = sqlx::query_as(
        "SELECT buyer_account_id, seller_account_id
           FROM portal.market_transaction WHERE id = $1",
    )
    .bind(transaction_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((comprador, vendedor)) = transacao else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if comprador != account_id {
        return Err(ErroPortalSql::Conflito);
    }
    let duplicada: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM portal.market_review
          WHERE transaction_id = $1 AND reviewer_account_id = $2",
    )
    .bind(transaction_id)
    .bind(account_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    if duplicada.is_some() {
        return Err(ErroPortalSql::Conflito);
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_review
           (transaction_id, reviewer_account_id, seller_account_id, rating, comment)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(transaction_id)
    .bind(account_id)
    .bind(vendedor)
    .bind(rating)
    .bind(comment)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query(
        "UPDATE portal.market_reputation
            SET rating_sum = rating_sum + $2, rating_count = rating_count + 1, updated_at = now()
          WHERE account_id = $1",
    )
    .bind(vendedor)
    .bind(i64::from(rating))
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    notificar(
        &mut tx,
        vendedor,
        "avaliacao_recebida",
        "transacao",
        transaction_id,
    )
    .await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({ "id": id.to_string() }))
}

/// Oculta ou reexibe a avaliação e corrige o placar; devolve `{changed}`.
///
/// # Errors
///
/// [`ErroPortalSql::NaoEncontrado`] quando a avaliação não existe.
pub async fn ocultar(pool: &PgPool, review_id: i64, hidden: bool) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let avaliacao: Option<(i64, i16, String)> = sqlx::query_as(
        "SELECT seller_account_id, rating, state FROM portal.market_review
          WHERE id = $1 FOR UPDATE",
    )
    .bind(review_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((vendedor, nota, estado)) = avaliacao else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    let proximo = if hidden { "oculto" } else { "visivel" };
    if estado == proximo {
        tx.rollback().await.map_err(sql)?;
        return Ok(json!({ "changed": false }));
    }
    sqlx::query("UPDATE portal.market_review SET state = $2 WHERE id = $1")
        .bind(review_id)
        .bind(proximo)
        .execute(&mut *tx)
        .await
        .map_err(sql)?;
    let (soma, contagem) = if hidden {
        (-i64::from(nota), -1)
    } else {
        (i64::from(nota), 1)
    };
    sqlx::query(
        "UPDATE portal.market_reputation
            SET rating_sum = rating_sum + $2, rating_count = rating_count + $3, updated_at = now()
          WHERE account_id = $1",
    )
    .bind(vendedor)
    .bind(soma)
    .bind(contagem)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({ "changed": true }))
}

/// Marca as notificações da conta como lidas; devolve quantas caíram.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde.
pub async fn marcar_lidas(pool: &PgPool, account_id: i64) -> Result<i64, ErroPortalSql> {
    let lidas = sqlx::query(
        "UPDATE portal.market_notification SET read_at = now()
          WHERE account_id = $1 AND read_at IS NULL",
    )
    .bind(account_id)
    .execute(pool)
    .await
    .map_err(sql)?
    .rows_affected();
    Ok(i64::try_from(lidas).unwrap_or(i64::MAX))
}
