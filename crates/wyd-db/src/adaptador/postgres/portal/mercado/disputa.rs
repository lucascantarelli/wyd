//! Disputa do mercado (`G4`): abertura pelas partes e decisão pela equipe.
//!
//! A decisão a favor do comprador estorna líquido do vendedor e devolve o bruto ao comprador, com
//! auditoria na mesma transação.

use super::super::erro::ErroPortalSql;
use super::comum::{mover, notificar, reputacao, saldo};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Abre a disputa e devolve `{id}`.
///
/// # Errors
///
/// [`ErroPortalSql::NaoEncontrado`] quando a transação não existe; [`ErroPortalSql::Conflito`] quando
/// quem abre não é parte ou já existe disputa viva.
pub async fn abrir(
    pool: &PgPool,
    account_id: i64,
    transaction_id: i64,
    reason_code: &str,
    description: &str,
) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let transacao: Option<(i64, i64, i64)> = sqlx::query_as(
        "SELECT buyer_account_id, seller_account_id, listing_id
           FROM portal.market_transaction WHERE id = $1",
    )
    .bind(transaction_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((comprador, vendedor, anuncio)) = transacao else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if account_id != comprador && account_id != vendedor {
        return Err(ErroPortalSql::Conflito);
    }
    let aberta: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM portal.market_dispute
          WHERE transaction_id = $1 AND state IN ('aberta', 'em_analise')",
    )
    .bind(transaction_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    if aberta.is_some() {
        return Err(ErroPortalSql::Conflito);
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_dispute
           (transaction_id, opened_by_account_id, reason_code, description)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(transaction_id)
    .bind(account_id)
    .bind(reason_code)
    .bind(description)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query("UPDATE portal.market_listing SET status = 'disputa' WHERE id = $1")
        .bind(anuncio)
        .execute(&mut *tx)
        .await
        .map_err(sql)?;
    reputacao(&mut tx, vendedor, true).await?;
    notificar(&mut tx, comprador, "disputa_aberta", "disputa", id).await?;
    notificar(&mut tx, vendedor, "disputa_aberta", "disputa", id).await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({ "id": id.to_string() }))
}

/// Decide a disputa e devolve `{state}`.
///
/// # Errors
///
/// [`ErroPortalSql::Conflito`] quando a disputa já estava decidida ou o estorno deixaria o vendedor
/// com saldo negativo.
pub async fn decidir(
    pool: &PgPool,
    person_id: i64,
    dispute_id: i64,
    resolution: &str,
) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let disputa: Option<(i64, String)> = sqlx::query_as(
        "SELECT transaction_id, state FROM portal.market_dispute
          WHERE id = $1 FOR UPDATE",
    )
    .bind(dispute_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((transacao, estado)) = disputa else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if estado != "aberta" && estado != "em_analise" {
        return Err(ErroPortalSql::Conflito);
    }
    let partes: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount
           FROM portal.market_transaction WHERE id = $1",
    )
    .bind(transacao)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    let (comprador, vendedor, bruto, _taxa, liquido) = partes;
    if resolution == "resolvida_comprador" {
        if saldo(&mut tx, vendedor).await?.unwrap_or(0) < liquido {
            // O vendedor já gastou o líquido: a devolução sai do próprio saldo restante.
            return Err(ErroPortalSql::Conflito);
        }
        mover(
            &mut tx,
            vendedor,
            -liquido,
            "estorno",
            &format!("dispute-{dispute_id}:seller"),
            "disputa",
            dispute_id,
        )
        .await?;
        mover(
            &mut tx,
            comprador,
            bruto,
            "estorno",
            &format!("dispute-{dispute_id}:buyer"),
            "disputa",
            dispute_id,
        )
        .await?;
    }
    sqlx::query(
        "UPDATE portal.market_dispute
            SET state = $2, resolution = $2, decided_by_person_id = $3, updated_at = now()
          WHERE id = $1",
    )
    .bind(dispute_id)
    .bind(resolution)
    .bind(person_id)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query(
        "INSERT INTO ops.audit_log (actor_kind, actor_id, actor_ref, action, target, detail)
         VALUES ('person', $1, NULL, 'market.dispute.decide', $2, $3)",
    )
    .bind(person_id)
    .bind(format!("dispute:{dispute_id}"))
    .bind(resolution)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    notificar(
        &mut tx,
        comprador,
        "disputa_decidida",
        "disputa",
        dispute_id,
    )
    .await?;
    notificar(&mut tx, vendedor, "disputa_decidida", "disputa", dispute_id).await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({ "state": resolution }))
}
