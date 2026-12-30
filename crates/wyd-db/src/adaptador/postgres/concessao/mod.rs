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
            for _ in 0..80 {
                let Some(slot) = economia::free_item_slot(&mut *conn, *character_id)
                    .await
                    .map_err(unavailable)?
                else {
                    return Err(ErroConcessao::Invalid(ViolacaoConcessao::InventoryFull));
                };
                if personagem::character_item_insert(
                    &mut *conn,
                    *character_id,
                    slot,
                    *item_index,
                    *qty,
                    0,
                )
                .await
                .map_err(unavailable)?
                {
                    return Ok(());
                }
            }
            Err(ErroConcessao::Invalid(ViolacaoConcessao::InventoryFull))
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
            if updated.is_none() {
                return Err(ErroConcessao::Invalid(ViolacaoConcessao::CharacterMissing));
            }
            Ok(())
        }
    }
}

mod aplicar;
pub use aplicar::aplicar;
