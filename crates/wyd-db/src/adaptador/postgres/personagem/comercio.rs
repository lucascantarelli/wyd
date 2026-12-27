//! SQL de moeda e slot do comércio de NPC (`SaveCharacterTrade`).
//!
//! O chamador já abriu a transação e travou a sessão; aqui a linha de
//! `game.character` é travada, depois o slot em `game.character_item`.

use sqlx::{PgConnection, Row};
use wyd_core::modelo::personagem::ItemResumo;

use super::item::item_de_linha;

/// Estado da linha de `game.character` travada para a troca.
pub(crate) struct CharacterTradeRow {
    pub(crate) account_id: i64,
    pub(crate) deleted: bool,
    pub(crate) coin: i64,
}

/// Trava a linha do personagem e devolve conta, exclusão e saldo de moeda.
pub(crate) async fn character_trade_lock(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterTradeRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT account_id, (deleted_at IS NOT NULL) AS deleted, coin
           FROM game.character
          WHERE id = $1
          FOR UPDATE",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|linha| {
            Ok(CharacterTradeRow {
                account_id: linha.try_get("account_id")?,
                deleted: linha.try_get("deleted")?,
                coin: linha.try_get("coin")?,
            })
        })
        .transpose()
}

/// Trava o slot do inventário e devolve o item no formato do core.
pub(crate) async fn character_item_lock(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
) -> Result<Option<ItemResumo>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 AND slot = $2
          FOR UPDATE",
    )
    .bind(character_id)
    .bind(slot)
    .fetch_optional(&mut *conn)
    .await?;
    found.as_ref().map(item_de_linha).transpose()
}

/// Grava a moeda e invalida a versão do personagem.
pub(crate) async fn character_trade_coin_update(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
    coin: i64,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE game.character
            SET coin = $3, version = version + 1
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .bind(coin)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Remove o item vendido do slot.
pub(crate) async fn character_trade_item_delete(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2",
    )
    .bind(character_id)
    .bind(slot)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}
