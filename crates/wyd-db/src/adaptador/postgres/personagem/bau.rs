//! SQL do baú da conta: carteira (`game.account_wallet`) e slots (`game.vault_item`).
//!
//! O chamador já abriu a transação e travou sessão, conta e personagem; aqui cada
//! linha é travada com `FOR UPDATE` antes do CAS e da escrita.

use sqlx::PgConnection;
use wyd_core::modelo::personagem::ItemResumo;

use super::item::item_de_linha;

/// Trava a conta para serializar carteira e slots do baú entre operações concorrentes.
///
/// Usa `FOR NO KEY UPDATE` para conflitar com outra serialização da mesma conta sem
/// bloquear `FOR KEY SHARE` de FKs que referenciam `game.account`.
pub(crate) async fn account_lock(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<bool, sqlx::Error> {
    let id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM game.account WHERE id = $1 FOR NO KEY UPDATE")
            .bind(account_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(id.is_some())
}

/// Trava a carteira da conta e devolve a moeda atual (`None` quando falta linha).
pub(crate) async fn vault_coin_lock(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1 FOR UPDATE")
        .bind(account_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Grava a moeda da carteira já travada.
pub(crate) async fn vault_coin_update(
    conn: &mut PgConnection,
    account_id: i64,
    coin: i64,
) -> Result<u64, sqlx::Error> {
    sqlx::query("UPDATE game.account_wallet SET coin = $2 WHERE account_id = $1")
        .bind(account_id)
        .bind(coin)
        .execute(&mut *conn)
        .await
        .map(|r| r.rows_affected())
}

/// Cria a carteira da conta com a moeda resultante (primeiro depósito).
pub(crate) async fn vault_coin_insert(
    conn: &mut PgConnection,
    account_id: i64,
    coin: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, $2)")
        .bind(account_id)
        .bind(coin)
        .execute(&mut *conn)
        .await
        .map(|_| ())
}

/// Trava um slot do baú e devolve o item no formato do core.
pub(crate) async fn vault_item_lock(
    conn: &mut PgConnection,
    account_id: i64,
    slot: i16,
) -> Result<Option<ItemResumo>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.vault_item
          WHERE account_id = $1 AND slot = $2
          FOR UPDATE",
    )
    .bind(account_id)
    .bind(slot)
    .fetch_optional(&mut *conn)
    .await?;
    found.as_ref().map(item_de_linha).transpose()
}

/// Remove o item do slot do baú.
pub(crate) async fn vault_item_delete(
    conn: &mut PgConnection,
    account_id: i64,
    slot: i16,
) -> Result<u64, sqlx::Error> {
    sqlx::query("DELETE FROM game.vault_item WHERE account_id = $1 AND slot = $2")
        .bind(account_id)
        .bind(slot)
        .execute(&mut *conn)
        .await
        .map(|r| r.rows_affected())
}
