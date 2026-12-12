use crate::adaptador::postgres::economia;
use crate::adaptador::postgres::entrega;
use crate::adaptador::postgres::personagem;
use crate::dominio::concessao::{
    Effect, ErroConcessao, PedidoConcessao, ReciboConcessao, TipoConcessao, ViolacaoConcessao,
};
use sqlx::PgPool;

/// Aplica um grant de forma idempotente.
///
/// # Errors
///
/// [`ErroConcessao::Duplicate`] quando a chave ja foi fechada.
/// [`ErroConcessao::Invalid`] quando o pedido ou o destino nao passam na regra.
/// [`ErroConcessao::Unavailable`] quando o driver falha.
pub async fn aplicar(
    pool: &PgPool,
    pedido: &PedidoConcessao,
) -> Result<ReciboConcessao, ErroConcessao> {
    // Converter PedidoConcessao -> campos (validação de campos).
    let (kind, account_id, character_id, item_index, qty, gold_amount, level_delta) =
        match pedido.kind {
            TipoConcessao::Item => {
                let character_id = pedido
                    .character_id
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                let item_index = pedido
                    .item_index
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                let qty = pedido
                    .qty
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                if qty < 1 {
                    return Err(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest));
                }
                (
                    "item",
                    None,
                    Some(character_id),
                    Some(item_index),
                    Some(qty),
                    None,
                    None,
                )
            }
            TipoConcessao::Gold => {
                let account_id = pedido
                    .account_id
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                let amount = pedido
                    .amount
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                if amount <= 0 {
                    return Err(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest));
                }
                (
                    "gold",
                    Some(account_id),
                    None,
                    None,
                    None,
                    Some(amount),
                    None,
                )
            }
            TipoConcessao::Level => {
                let character_id = pedido
                    .character_id
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                let delta = pedido
                    .level_delta
                    .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest))?;
                if delta <= 0 {
                    return Err(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest));
                }
                (
                    "level",
                    None,
                    Some(character_id),
                    None,
                    None,
                    None,
                    Some(delta),
                )
            }
        };

    if pedido.idempotency_key.len() != 36 {
        return Err(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest));
    }

    let mut tx = pool.begin().await.map_err(|e| ErroConcessao::Unavailable {
        detail: e.to_string(),
    })?;

    // Idempotência: se a chave já existe, devolve Duplicate.
    let existing: Option<i64> =
        sqlx::query_scalar("SELECT id FROM ops.delivery_queue WHERE idempotency_key = $1::uuid")
            .bind(&pedido.idempotency_key)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ErroConcessao::Unavailable {
                detail: e.to_string(),
            })?;

    if let Some(existing_id) = existing {
        tx.rollback().await.ok();
        return Err(ErroConcessao::Duplicate {
            delivery_id: existing_id,
        });
    }

    // Enfileira (pending).
    let delivery_id: i64 = sqlx::query_scalar(
        "INSERT INTO ops.delivery_queue (idempotency_key, kind, account_id, character_id, item_index, qty, gold_amount, level_delta, status) \
         VALUES ($1::uuid,$2,$3,$4,$5,$6,$7,$8,'pending') RETURNING id",
    )
    .bind(&pedido.idempotency_key)
    .bind(kind)
    .bind(account_id)
    .bind(character_id)
    .bind(item_index)
    .bind(qty)
    .bind(gold_amount)
    .bind(level_delta)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ErroConcessao::Unavailable {
        detail: e.to_string(),
    })?;

    // Reivindica a linha.
    let claimed = entrega::delivery_claim_by_key(&mut tx, delivery_id)
        .await
        .map_err(|e| ErroConcessao::Unavailable {
            detail: e.to_string(),
        })?;
    if !claimed {
        tx.rollback().await.ok();
        return Err(ErroConcessao::Unavailable {
            detail: "falha ao reivindicar entrega".to_owned(),
        });
    }

    // Aplica o efeito.
    let effect = match kind {
        "item" => crate::dominio::concessao::Effect::Item {
            character_id: character_id.unwrap(),
            item_index: item_index.unwrap(),
            qty: qty.unwrap(),
        },
        "gold" => crate::dominio::concessao::Effect::Gold {
            account_id: account_id.unwrap(),
            amount: gold_amount.unwrap(),
        },
        "level" => crate::dominio::concessao::Effect::Level {
            character_id: character_id.unwrap(),
            delta: level_delta.unwrap(),
        },
        _ => {
            tx.rollback().await.ok();
            return Err(ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest));
        }
    };

    // Need access to apply_effect - it's in the same module (concessao_adapter = this module)
    // But apply_effect takes &mut PgConnection, not &mut Transaction. Transaction derefs to PgConnection.
    match super::apply_effect(&mut tx, &effect).await {
        Ok(()) => {
            entrega::delivery_mark_applied(&mut tx, delivery_id)
                .await
                .map_err(|e| ErroConcessao::Unavailable {
                    detail: e.to_string(),
                })?;
            tx.commit().await.map_err(|e| ErroConcessao::Unavailable {
                detail: e.to_string(),
            })?;
            Ok(ReciboConcessao {
                delivery_id,
                replayed: false,
            })
        }
        Err(e) => {
            if let ErroConcessao::Invalid(v) = &e {
                let _ = entrega::delivery_mark_failed(&mut tx, delivery_id, &v.to_string()).await;
            }
            tx.rollback().await.ok();
            Err(e)
        }
    }
}
