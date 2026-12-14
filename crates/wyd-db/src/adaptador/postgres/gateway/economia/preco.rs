//! Preço de item por NPC: `PUT /items/{item_index}/prices/{npc_id}`.

use super::comum::{hash_canonico, map_sql};
use super::{ErroEconomiaDb, PrecoAlterado, ResultadoPrecoDb, ACAO_PRECO, CHAMADOR, ROTA_PRECO};
use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::PgPool;

#[allow(clippy::too_many_arguments)]
/// Altera o preço de compra e venda de um item para um NPC, com auditoria.
pub async fn alterar_preco(
    pool: &PgPool,
    item_index: i32,
    npc_id: i32,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    buy_price: i64,
    sell_price: i64,
    expected_buy_price: i64,
    expected_sell_price: i64,
) -> Result<ResultadoPrecoDb, ErroEconomiaDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroEconomiaDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_PRECO, chave, &body_sha).await {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoPrecoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::ErroInterno);
        }
    }
    // travar
    let antes: Option<(i64, i64)> = sqlx::query_as("SELECT buy_price, sell_price FROM game.item_price WHERE item_index = $1 AND npc_id = $2 FOR UPDATE")
        .bind(item_index).bind(npc_id).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let Some((buy_antes, sell_antes)) = antes else {
        // Par item/NPC ausente: a reserva `in_progress` vira `failed` e commita (contrato C4).
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_PRECO, chave).await;
        let _ = tx.commit().await;
        return Err(ErroEconomiaDb::ItemNaoEncontrado);
    };
    if buy_antes != expected_buy_price || sell_antes != expected_sell_price {
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_PRECO, chave).await;
        let _ = tx.commit().await;
        return Err(ErroEconomiaDb::EstadoDivergente);
    }
    // gravar
    let (buy_price2, sell_price2, updated_at): (i64, i64, String) = sqlx::query_as(
        "UPDATE game.item_price SET buy_price = $3, sell_price = $4 WHERE item_index = $1 AND npc_id = $2 RETURNING buy_price, sell_price, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
    ).bind(item_index).bind(npc_id).bind(buy_price).bind(sell_price).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?.ok_or(ErroEconomiaDb::ItemNaoEncontrado)?;
    // auditar
    let detalhe = json!({"before":{"buy_price":buy_antes,"sell_price":sell_antes},"after":{"buy_price":buy_price2,"sell_price":sell_price2},"trace_id":trace_id}).to_string();
    let audit_id: i64 = sqlx::query_scalar("INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, $2, $3, $4) RETURNING id")
        .bind(staff_person_id).bind(ACAO_PRECO).bind(format!("item:{item_index}:{npc_id}")).bind(detalhe).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let corpo = json!({"item_index":item_index,"npc_id":npc_id,"buy_price":buy_price2,"sell_price":sell_price2,"updated_at":updated_at,"audit_id":audit_id}).to_string();
    if let Err(e) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        "PUT",
        ROTA_PRECO,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(match e {
            idem::ErroIdempotenciaSql::BancoIndisponivel => ErroEconomiaDb::BancoIndisponivel,
            _ => ErroEconomiaDb::ErroInterno,
        });
    }
    tx.commit().await.map_err(|_| ErroEconomiaDb::ErroInterno)?;
    Ok(ResultadoPrecoDb::Executada(PrecoAlterado {
        item_index,
        npc_id,
        buy_price: buy_price2,
        sell_price: sell_price2,
        updated_at,
        audit_id,
    }))
}
