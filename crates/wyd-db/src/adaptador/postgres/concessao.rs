//! Adaptador de concessão de grant: SQL e conversão de linha.

use crate::adaptador::postgres::economia;
use crate::adaptador::postgres::entrega;
use crate::adaptador::postgres::personagem;
use crate::dominio::concessao::{Effect, ErroConcessao, ViolacaoConcessao};
use crate::migracao::erro::redigir_dsn;
use sqlx::PgConnection;

fn unavailable(error: sqlx::Error) -> ErroConcessao {
    ErroConcessao::Unavailable {
        detail: redigir_dsn(&error.to_string()),
    }
}

pub(crate) fn effect_from_row(row: &entrega::DeliveryRow) -> Result<Effect, ViolacaoConcessao> {
    match row.kind.as_str() {
        "item" => match (row.character_id, row.item_index, row.qty) {
            (Some(character_id), Some(item_index), Some(qty)) if item_index >= 0 && qty >= 1 => {
                Ok(Effect::Item {
                    character_id,
                    item_index,
                    qty,
                })
            }
            _ => Err(ViolacaoConcessao::InvalidRequest),
        },
        "gold" => match (row.account_id, row.gold_amount) {
            (Some(account_id), Some(amount)) if amount > 0 => {
                Ok(Effect::Gold { account_id, amount })
            }
            _ => Err(ViolacaoConcessao::InvalidRequest),
        },
        "level" => match (row.character_id, row.level_delta) {
            (Some(character_id), Some(delta)) if delta > 0 => Ok(Effect::Level {
                character_id,
                delta,
            }),
            _ => Err(ViolacaoConcessao::InvalidRequest),
        },
        _ => Err(ViolacaoConcessao::InvalidRequest),
    }
}

/// Aplica o efeito dentro da transação corrente.
pub(crate) async fn apply_effect(
    conn: &mut PgConnection,
    effect: &Effect,
) -> Result<(), ErroConcessao> {
    match effect {
        Effect::Item {
            character_id,
            item_index,
            qty,
        } => {
            let destino = personagem::character_destination(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::CharacterMissing))?;
            if destino.deleted {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::CharacterDeleted));
            }
            if destino.blocked {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::AccountBlocked));
            }
            let slot = economia::free_item_slot(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::InventoryFull))?;
            personagem::character_item_insert(&mut *conn, *character_id, slot, *item_index, *qty)
                .await
                .map_err(unavailable)
        }
        Effect::Gold { account_id, amount } => {
            let destino = economia::account_destination(&mut *conn, *account_id)
                .await
                .map_err(unavailable)?
                .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::AccountMissing))?;
            if !destino.active {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::AccountClosed));
            }
            if destino.blocked {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::AccountBlocked));
            }
            let saldo = economia::wallet_credit(&mut *conn, *account_id, *amount)
                .await
                .map_err(unavailable)?
                .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::BalanceOverflow))?;
            economia::ledger_append(&mut *conn, *account_id, *amount, saldo, "grant")
                .await
                .map_err(unavailable)
        }
        Effect::Level {
            character_id,
            delta,
        } => {
            let destino = personagem::character_destination(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(ErroConcessao::Invalid(ViolacaoConcessao::CharacterMissing))?;
            if destino.deleted {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::CharacterDeleted));
            }
            if destino.blocked {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::AccountBlocked));
            }
            if destino.level.saturating_add(*delta) > 400 {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::LevelOverflow));
            }
            let updated = personagem::character_level_add(&mut *conn, *character_id, *delta)
                .await
                .map_err(unavailable)?;
            if updated == 0 {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::CharacterMissing));
            }
            Ok(())
        }
    }
}
use crate::dominio::concessao::{
    ErroConcessao, PedidoConcessao, ReciboConcessao, TipoConcessao, ViolacaoConcessao,
};
use sqlx::PgPool;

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
    match apply_effect(&mut tx, &effect).await {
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
