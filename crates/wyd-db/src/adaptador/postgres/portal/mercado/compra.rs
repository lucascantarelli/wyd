//! Compra de anúncio (`G4`): carteira, entrega e transação na mesma chamada.
//!
//! O comprador paga o preço bruto, o vendedor recebe o líquido, a taxa vai para a conta zero e a
//! custódia é entregue ao personagem do comprador. Retry da mesma chave devolve a transação gravada.

use super::super::erro::ErroPortalSql;
use super::comum::{derivada, mover, notificar, personagem_da_conta, reputacao, taxa_sumidouro};
use crate::porta::mercado::{self, ErroMercadoDb, ResultadoMercadoDb};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Compra o anúncio e devolve o resumo financeiro.
///
/// # Errors
///
/// [`ErroPortalSql::Conflito`] quando o anúncio não está à venda, é da própria conta, fecha um ciclo
/// entre as mesmas contas ou o saldo não cobre o preço.
pub async fn comprar(
    pool: &PgPool,
    account_id: i64,
    listing_id: i64,
    character_id: i64,
    chave: &str,
    trace: &str,
) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let anterior: Option<i64> =
        sqlx::query_scalar("SELECT id FROM portal.market_transaction WHERE idempotency_key = $1")
            .bind(chave)
            .fetch_optional(&mut *tx)
            .await
            .map_err(sql)?;
    if let Some(id) = anterior {
        tx.rollback().await.map_err(sql)?;
        return Ok(json!({ "transaction_id": id.to_string(), "reused": true }));
    }

    let anuncio: Option<(i64, i64, i32, String, i64)> = sqlx::query_as(
        "SELECT seller_account_id, price, fee_bps, status, escrow_ref
           FROM portal.market_listing WHERE id = $1 FOR UPDATE",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((vendedor, bruto, fee_bps, status, escrow)) = anuncio else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if status != "ativo" {
        return Err(ErroPortalSql::Conflito);
    }
    if vendedor == account_id {
        return Err(ErroPortalSql::Conflito);
    }
    if !personagem_da_conta(&mut tx, character_id, account_id).await? {
        return Err(ErroPortalSql::Conflito);
    }
    let ciclo: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM portal.market_transaction
          WHERE buyer_account_id = $1 AND seller_account_id = $2
            AND settled_at > now() - interval '7 days'",
    )
    .bind(vendedor)
    .bind(account_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    if ciclo.is_some() {
        return Err(ErroPortalSql::Conflito);
    }

    let taxa = (bruto * i64::from(fee_bps)) / 10_000;
    let liquido = bruto - taxa;
    mover(
        &mut tx,
        account_id,
        -bruto,
        "compra",
        &derivada(chave, "buyer"),
        "anuncio",
        listing_id,
    )
    .await?;
    mover(
        &mut tx,
        vendedor,
        liquido,
        "venda",
        &derivada(chave, "seller"),
        "anuncio",
        listing_id,
    )
    .await?;

    match mercado::entregar(
        pool,
        escrow,
        account_id,
        trace,
        &derivada(chave, "deliver"),
        "{}",
        "retido",
        character_id,
    )
    .await
    {
        Ok(ResultadoMercadoDb::Executada(_) | ResultadoMercadoDb::Replay { .. }) => {}
        Err(erro) => return Err(de_mercado(erro)),
    }
    taxa_sumidouro(&mut tx, taxa, &derivada(chave, "fee"), listing_id).await?;
    let transacao: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_transaction
           (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
            fee_bps, escrow_ref, idempotency_key, settled_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) RETURNING id",
    )
    .bind(listing_id)
    .bind(account_id)
    .bind(vendedor)
    .bind(bruto)
    .bind(taxa)
    .bind(liquido)
    .bind(fee_bps)
    .bind(escrow)
    .bind(chave)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query(
        "UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1",
    )
    .bind(listing_id)
    .execute(&mut *tx)
    .await
    .map_err(sql)?;
    reputacao(&mut tx, vendedor, false).await?;
    notificar(&mut tx, vendedor, "vendido", "transacao", transacao).await?;
    notificar(&mut tx, account_id, "arrematado", "transacao", transacao).await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({
        "transaction_id": transacao.to_string(),
        "gross": bruto,
        "fee": taxa,
        "net": liquido,
        "reused": false,
    }))
}

fn de_mercado(erro: ErroMercadoDb) -> ErroPortalSql {
    match erro {
        ErroMercadoDb::BancoIndisponivel => ErroPortalSql::Indisponivel,
        ErroMercadoDb::PersonagemNaoEncontrado
        | ErroMercadoDb::CustodiaNaoEncontrada
        | ErroMercadoDb::SlotVazio => ErroPortalSql::NaoEncontrado,
        ErroMercadoDb::InventarioCheio
        | ErroMercadoDb::EstadoDivergente
        | ErroMercadoDb::EstadoCustodia
        | ErroMercadoDb::IdempotenciaReusada
        | ErroMercadoDb::IdempotenciaEmExecucao => ErroPortalSql::Conflito,
        ErroMercadoDb::RegraViolacao => ErroPortalSql::Regra,
        _ => ErroPortalSql::Interno,
    }
}
