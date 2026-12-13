//! Custódia (`hold`) de um item da mochila.

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

use super::comum::{abrir, erro_dominio, hash_canonico, map_sql, RetratoItem};
use super::{
    CustodiaDb, ErroMercadoDb, ResultadoMercadoDb, ACAO_CUSTODIA, CHAMADOR, METODO, ROTA_CUSTODIA,
};

/// Custódia (`hold`) de um item da mochila.
#[allow(clippy::too_many_arguments)]
pub async fn custodiar(
    pool: &PgPool,
    character_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    slot: i16,
    expected_item_index: i64,
    listing_ref: i64,
) -> Result<ResultadoMercadoDb<CustodiaDb>, ErroMercadoDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_CUSTODIA, chave, &body_sha)
        .await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoMercadoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::ErroInterno);
        }
    }

    let resultado = persistir_custodia(
        &mut tx,
        character_id,
        ator_conta_id,
        trace_id,
        chave,
        slot,
        expected_item_index,
        listing_ref,
    )
    .await;

    match resultado {
        Ok(resposta) => {
            let corpo = json!({
                "escrow_id": resposta.escrow_id,
                "state": resposta.state,
                "character_id": resposta.character_id,
                "item_index": resposta.item_index,
                "qty": resposta.qty,
                "refine": resposta.refine,
                "ancient": resposta.ancient,
                "gem_effect": resposta.gem_effect,
                "gem_value": resposta.gem_value,
                "audit_id": resposta.audit_id,
            })
            .to_string();
            if let Err(e) = idem::concluir_idempotencia(
                &mut tx,
                CHAMADOR,
                METODO,
                ROTA_CUSTODIA,
                chave,
                200,
                &corpo,
                Some(resposta.audit_id),
            )
            .await
            {
                let _ = tx.rollback().await;
                return Err(match e {
                    idem::ErroIdempotenciaSql::BancoIndisponivel => {
                        ErroMercadoDb::BancoIndisponivel
                    }
                    _ => ErroMercadoDb::ErroInterno,
                });
            }
            tx.commit().await.map_err(|_| ErroMercadoDb::ErroInterno)?;
            Ok(ResultadoMercadoDb::Executada(resposta))
        }
        Err(erro) if erro_dominio(&erro) => {
            let _ =
                idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_CUSTODIA, chave).await;
            let _ = tx.commit().await;
            Err(erro)
        }
        Err(erro) => {
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn persistir_custodia(
    tx: &mut Transaction<'_, Postgres>,
    character_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    slot: i16,
    expected_item_index: i64,
    listing_ref: i64,
) -> Result<CustodiaDb, ErroMercadoDb> {
    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(character_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| map_sql(&e))?;
    let conta = conta.ok_or(ErroMercadoDb::PersonagemNaoEncontrado)?;
    if conta != ator_conta_id {
        return Err(ErroMercadoDb::ContaDivergente);
    }

    let item: Option<RetratoItem> = sqlx::query_as(
        "SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 AND slot = $2",
    )
    .bind(character_id)
    .bind(slot)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    let item = item.ok_or(ErroMercadoDb::SlotVazio)?;
    if i64::from(item.0) != expected_item_index {
        return Err(ErroMercadoDb::EstadoDivergente);
    }

    let ja_retido: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM game.market_escrow
          WHERE listing_ref = $1 AND state = 'retido'
          LIMIT 1",
    )
    .bind(listing_ref as i32)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    if ja_retido.is_some() {
        return Err(ErroMercadoDb::ItemJaCustodiado);
    }

    let retirado: Option<RetratoItem> = sqlx::query_as(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2 AND item_index = $3
          RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(character_id)
    .bind(slot)
    .bind(item.0)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    let retirado = retirado.ok_or(ErroMercadoDb::SlotVazio)?;

    let (escrow_id, state): (i64, String) = sqlx::query_as(
        r#"
        INSERT INTO game.market_escrow
               (character_id, item_index, qty, refine, ancient, gem_effect,
                gem_value, flags, state, listing_ref, idempotency_key)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'retido', $9, $10)
        RETURNING id, state
        "#,
    )
    .bind(character_id)
    .bind(retirado.0)
    .bind(retirado.1)
    .bind(retirado.2)
    .bind(retirado.3)
    .bind(retirado.4)
    .bind(retirado.5)
    .bind(retirado.6)
    .bind(listing_ref as i32)
    .bind(chave)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    let detalhe = json!({
        "item_index": retirado.0,
        "qty": retirado.1,
        "listing_ref": listing_ref,
        "escrow_id": escrow_id,
        "trace_id": trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(ator_conta_id)
    .bind(ACAO_CUSTODIA)
    .bind(format!("character:{character_id}:slot:{slot}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    Ok(CustodiaDb {
        escrow_id,
        state,
        character_id,
        item_index: i64::from(retirado.0),
        qty: i64::from(retirado.1),
        refine: i64::from(retirado.2),
        ancient: retirado.3,
        gem_effect: i64::from(retirado.4),
        gem_value: i64::from(retirado.5),
        audit_id,
    })
}
