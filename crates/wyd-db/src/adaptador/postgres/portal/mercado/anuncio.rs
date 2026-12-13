//! Criação de anúncio (`G4`): item, custódia e linha de `market_listing`.
//!
//! A linha nasce como `rascunho`, a custódia é pedida ao mesmo gateway (`game.market_escrow`) e só
//! então o anúncio vira `ativo`. Falha na custódia apaga o rascunho. Retry da mesma chave devolve o
//! anúncio já criado.

use super::super::erro::ErroPortalSql;
use super::comum::{chave_valida, personagem_da_conta, taxa, MAX_ANUNCIOS};
use crate::porta::mercado::{self, ErroMercadoDb, ResultadoMercadoDb};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

fn de_mercado(erro: ErroMercadoDb) -> ErroPortalSql {
    match erro {
        ErroMercadoDb::BancoIndisponivel => ErroPortalSql::Indisponivel,
        ErroMercadoDb::PersonagemNaoEncontrado
        | ErroMercadoDb::CustodiaNaoEncontrada
        | ErroMercadoDb::SlotVazio => ErroPortalSql::NaoEncontrado,
        ErroMercadoDb::ContaDivergente
        | ErroMercadoDb::EstadoDivergente
        | ErroMercadoDb::ItemJaCustodiado
        | ErroMercadoDb::InventarioCheio
        | ErroMercadoDb::IdempotenciaReusada
        | ErroMercadoDb::IdempotenciaEmExecucao
        | ErroMercadoDb::EstadoCustodia => ErroPortalSql::Conflito,
        ErroMercadoDb::RegraViolacao => ErroPortalSql::Regra,
        ErroMercadoDb::ErroInterno => ErroPortalSql::Interno,
    }
}

/// Entrada já validada do anúncio.
pub struct PedidoAnuncio<'a> {
    /// Conta vendedora.
    pub account_id: i64,
    /// Personagem dono do item.
    pub character_id: i64,
    /// Slot de origem na mochila.
    pub slot: i16,
    /// Quantidade anunciada.
    pub qty: i32,
    /// Preço pedido.
    pub price: i64,
    /// `venda` ou `leilao`.
    pub kind: &'a str,
    /// Prazo do leilão em RFC 3339.
    pub ends_at: Option<&'a str>,
    /// Preço de compra imediata.
    pub buyout_price: Option<i64>,
    /// Chave de idempotência.
    pub chave: &'a str,
}

/// Item encontrado no slot.
struct ItemSlot {
    item_index: i32,
    refine: i16,
    ancient: bool,
    gem_effect: i16,
    gem_value: i16,
    flags: i32,
}

/// Cria o anúncio e devolve `{id, reused}`.
///
/// # Errors
///
/// [`ErroPortalSql::NaoEncontrado`] quando o slot está vazio; [`ErroPortalSql::Conflito`] quando o
/// item ou o limite de anúncios recusa a operação.
pub async fn criar(
    pool: &PgPool,
    pedido: &PedidoAnuncio<'_>,
    trace: &str,
) -> Result<Value, ErroPortalSql> {
    if !chave_valida(pedido.chave) {
        return Err(ErroPortalSql::Regra);
    }
    if let Some(id) = anuncio_por_chave(pool, pedido.chave).await? {
        return Ok(json!({ "id": id.to_string(), "reused": true }));
    }

    let mut tx = pool.begin().await.map_err(sql)?;
    if !personagem_da_conta(&mut tx, pedido.character_id, pedido.account_id).await? {
        return Err(ErroPortalSql::Conflito);
    }
    let ativos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portal.market_listing
          WHERE seller_account_id = $1 AND status = 'ativo'",
    )
    .bind(pedido.account_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    if ativos >= MAX_ANUNCIOS {
        return Err(ErroPortalSql::Conflito);
    }
    let item = item_do_slot(&mut tx, pedido.character_id, pedido.slot).await?;
    let Some(item) = item else {
        return Err(ErroPortalSql::NaoEncontrado);
    };
    let fee = taxa(&mut tx).await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.market_listing
           (seller_account_id, character_id, item_index, item_kind_slug, qty, refine, ancient,
            gem_effect, gem_value, flags, kind, price, buyout_price, fee_bps, ends_at,
            status, escrow_ref)
         VALUES ($1, $2, $3,
                 (SELECT kind_slug FROM content.item_catalog WHERE item_index = $3),
                 $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14::timestamptz,
                 'rascunho', NULL)
         RETURNING id",
    )
    .bind(pedido.account_id)
    .bind(pedido.character_id)
    .bind(item.item_index)
    .bind(pedido.qty)
    .bind(item.refine)
    .bind(item.ancient)
    .bind(item.gem_effect)
    .bind(item.gem_value)
    .bind(item.flags)
    .bind(pedido.kind)
    .bind(pedido.price)
    .bind(pedido.buyout_price)
    .bind(fee)
    .bind(pedido.ends_at)
    .fetch_one(&mut *tx)
    .await
    .map_err(sql)?;
    tx.commit().await.map_err(sql)?;

    let corpo = json!({
        "slot": pedido.slot,
        "item_index": item.item_index,
        "qty": pedido.qty,
        "refine": item.refine,
        "ancient": item.ancient,
        "gem_effect": item.gem_effect,
        "gem_value": item.gem_value,
        "flags": item.flags,
    })
    .to_string();

    let escrow = match mercado::custodiar(
        pool,
        pedido.character_id,
        pedido.account_id,
        trace,
        pedido.chave,
        &corpo,
        pedido.slot,
        i64::from(item.item_index),
        id,
    )
    .await
    {
        Ok(ResultadoMercadoDb::Executada(custodia)) => custodia.escrow_id,
        Ok(ResultadoMercadoDb::Replay { corpo, .. }) => {
            let corpo: Value = serde_json::from_str(&corpo).map_err(|_| ErroPortalSql::Interno)?;
            corpo
                .get("id")
                .or_else(|| corpo.get("escrow_id"))
                .and_then(Value::as_i64)
                .ok_or(ErroPortalSql::Interno)?
        }
        Err(erro) => {
            let _ = sqlx::query(
                "DELETE FROM portal.market_listing WHERE id = $1 AND status = 'rascunho'",
            )
            .bind(id)
            .execute(pool)
            .await;
            return Err(de_mercado(erro));
        }
    };

    sqlx::query(
        "UPDATE portal.market_listing
            SET status = 'ativo', escrow_ref = $2, updated_at = now()
          WHERE id = $1 AND status = 'rascunho'",
    )
    .bind(id)
    .bind(escrow)
    .execute(pool)
    .await
    .map_err(sql)?;
    Ok(json!({ "id": id.to_string(), "reused": false }))
}

/// Anúncio já criado pela mesma chave de custódia.
async fn anuncio_por_chave(pool: &PgPool, chave: &str) -> Result<Option<i64>, ErroPortalSql> {
    sqlx::query_scalar(
        "SELECT l.id FROM portal.market_listing l
           JOIN game.market_escrow e ON e.id = l.escrow_ref
          WHERE e.idempotency_key = $1",
    )
    .bind(chave)
    .fetch_optional(pool)
    .await
    .map_err(sql)
}

/// Item do slot do personagem.
async fn item_do_slot(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    character_id: i64,
    slot: i16,
) -> Result<Option<ItemSlot>, ErroPortalSql> {
    let linha: Option<(i32, i16, bool, i16, i16, i32)> = sqlx::query_as(
        "SELECT item_index, refine, ancient, gem_effect, gem_value, flags
           FROM portal.v_character_item WHERE character_id = $1 AND slot = $2",
    )
    .bind(character_id)
    .bind(slot)
    .fetch_optional(&mut **tx)
    .await
    .map_err(sql)?;
    Ok(linha.map(
        |(item_index, refine, ancient, gem_effect, gem_value, flags)| ItemSlot {
            item_index,
            refine,
            ancient,
            gem_effect,
            gem_value,
            flags,
        },
    ))
}
