//! Fechamento de leilão (`G4`): vencedor, carteira, entrega e transação.
//!
//! O estado do anúncio é o cadeado da idempotência: repetir o fechamento não cobra duas vezes.
//! Sem lance, o anúncio expira e a custódia volta ao vendedor.

use super::super::erro::ErroPortalSql;
use super::comum::{mover, notificar, reputacao, taxa, taxa_sumidouro};
use crate::porta::mercado::{self, ErroMercadoDb, ResultadoMercadoDb};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

fn de_mercado(erro: ErroMercadoDb) -> ErroPortalSql {
    match erro {
        ErroMercadoDb::BancoIndisponivel => ErroPortalSql::Indisponivel,
        ErroMercadoDb::CustodiaNaoEncontrada => ErroPortalSql::NaoEncontrado,
        ErroMercadoDb::RegraViolacao => ErroPortalSql::Regra,
        _ => ErroPortalSql::Conflito,
    }
}

/// Fecha um leilão vencido; devolve `{closed, reason?}` ou o resumo da venda.
///
/// # Errors
///
/// [`ErroPortalSql::Conflito`] quando o vencedor não tem personagem para receber o item.
pub async fn fechar(pool: &PgPool, listing_id: i64, trace: &str) -> Result<Value, ErroPortalSql> {
    let mut tx = pool.begin().await.map_err(sql)?;
    let anuncio: Option<(i64, String, String, Option<String>, i64)> = sqlx::query_as(
        "SELECT seller_account_id, kind, status,
                to_char(ends_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'),
                escrow_ref
           FROM portal.market_listing WHERE id = $1 FOR UPDATE",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((vendedor, kind, status, ends_at, escrow)) = anuncio else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    if kind != "leilao" || status != "ativo" {
        tx.rollback().await.map_err(sql)?;
        return Ok(json!({ "closed": false, "reason": "ja_fechado" }));
    }
    let instante: String = sqlx::query_scalar(
        "SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')",
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    if !ends_at.is_some_and(|texto| texto <= instante) {
        tx.rollback().await.map_err(sql)?;
        return Ok(json!({ "closed": false, "reason": "ainda_aberto" }));
    }

    let vencedor: Option<(i64, i64, i64)> = sqlx::query_as(
        "SELECT id, bidder_account_id, amount FROM portal.market_bid
          WHERE listing_id = $1 AND status = 'ativo'
          ORDER BY amount DESC LIMIT 1 FOR UPDATE",
    )
    .bind(listing_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some((lance_id, comprador, bruto)) = vencedor else {
        sqlx::query("UPDATE portal.market_listing SET status = 'expirado', updated_at = now() WHERE id = $1")
            .bind(listing_id)
            .execute(&mut *tx)
            .await
            .map_err(sql)?;
        notificar(&mut tx, vendedor, "expirado", "anuncio", listing_id).await?;
        tx.commit().await.map_err(sql)?;
        devolver(pool, escrow, vendedor, listing_id, trace).await?;
        return Ok(json!({ "closed": true, "winner": Value::Null }));
    };

    let personagem: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM portal.v_character
          WHERE account_id = $1 AND deleted_at IS NULL ORDER BY slot LIMIT 1",
    )
    .bind(comprador)
    .fetch_optional(&mut *tx)
    .await
    .map_err(sql)?;
    let Some(personagem) = personagem else {
        return Err(ErroPortalSql::Conflito);
    };
    let fee_bps = taxa(&mut tx).await?;
    let taxa_valor = (bruto * i64::from(fee_bps)) / 10_000;
    let liquido = bruto - taxa_valor;
    mover(
        &mut tx,
        vendedor,
        liquido,
        "venda",
        &format!("portal-close-{listing_id}-seller"),
        "anuncio",
        listing_id,
    )
    .await?;
    match mercado::entregar(
        pool,
        escrow,
        comprador,
        trace,
        &format!("portal-close-{listing_id}-deliver"),
        "{}",
        "retido",
        personagem,
    )
    .await
    {
        Ok(ResultadoMercadoDb::Executada(_) | ResultadoMercadoDb::Replay { .. }) => {}
        Err(erro) => return Err(de_mercado(erro)),
    }
    taxa_sumidouro(
        &mut tx,
        taxa_valor,
        &format!("portal-close-{listing_id}-fee"),
        listing_id,
    )
    .await?;
    let transacao: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_transaction
           (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
            fee_bps, escrow_ref, idempotency_key, settled_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) RETURNING id",
    )
    .bind(listing_id)
    .bind(comprador)
    .bind(vendedor)
    .bind(bruto)
    .bind(taxa_valor)
    .bind(liquido)
    .bind(fee_bps)
    .bind(escrow)
    .bind(format!("portal-close-{listing_id}"))
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    sqlx::query("UPDATE portal.market_bid SET status = 'vencedor' WHERE id = $1")
        .bind(lance_id)
        .execute(&mut *tx)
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
    notificar(&mut tx, comprador, "arrematado", "transacao", transacao).await?;
    notificar(&mut tx, vendedor, "vendido", "transacao", transacao).await?;
    tx.commit().await.map_err(sql)?;
    Ok(json!({
        "closed": true,
        "transaction_id": transacao.to_string(),
        "winner": comprador.to_string(),
    }))
}

/// Fecha todos os leilões vencidos, um por transação.
///
/// # Errors
///
/// [`ErroPortalSql::Indisponivel`] quando o banco não responde na leitura da fila.
pub async fn fechar_vencidos(pool: &PgPool, limite: i64) -> Result<Value, ErroPortalSql> {
    let vencidos: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM portal.market_listing
          WHERE kind = 'leilao' AND status = 'ativo' AND ends_at <= now()
          ORDER BY ends_at LIMIT $1",
    )
    .bind(limite)
    .fetch_all(pool)
    .await
    .map_err(sql)?;
    let mut resultados = Vec::new();
    for id in vencidos {
        // A chave do pedido vira chave de idempotência da entrega/devolução: precisa ter 16 caracteres
        // úteis e ser única por leilão, ou o segundo fechamento do lote colide no registro.
        let chave = format!("market-job-close-{id}");
        let resultado = match fechar(pool, id, &chave).await {
            Ok(valor) => valor,
            Err(_) => json!({ "id": id.to_string(), "error": "falha ao fechar" }),
        };
        resultados.push(resultado);
    }
    Ok(Value::Array(resultados))
}

/// Devolve a custódia ao vendedor.
async fn devolver(
    pool: &PgPool,
    escrow: i64,
    vendedor: i64,
    listing_id: i64,
    trace: &str,
) -> Result<(), ErroPortalSql> {
    match mercado::devolver(
        pool,
        escrow,
        vendedor,
        trace,
        &format!("portal-close-{listing_id}-return"),
        "{}",
        "retido",
        "leilao expirado",
    )
    .await
    {
        Ok(ResultadoMercadoDb::Executada(_) | ResultadoMercadoDb::Replay { .. }) => Ok(()),
        Err(erro) => Err(de_mercado(erro)),
    }
}
