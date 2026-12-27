//! Leitura do baú da conta (`game.account_wallet` e `game.vault_item`).

use super::erros::map_erro_sql;
use crate::adaptador::postgres::personagem;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::{BauDeConta, ItemBau};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

fn u8_de_i16(valor: i16) -> u8 {
    u8::try_from(valor).unwrap_or(0)
}

fn conta_bigint(account_id: AccountId) -> Result<i64, StoreError> {
    i64::try_from(account_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))
}

fn item_bau_de_linha(linha: &PgRow) -> Result<ItemBau, StoreError> {
    let slot: i16 = linha.try_get("slot").map_err(|e| map_erro_sql(&e))?;
    let item = personagem::item_de_linha(linha).map_err(|e| map_erro_sql(&e))?;
    Ok(ItemBau {
        slot: u8_de_i16(slot),
        item,
    })
}

/// Lê só a moeda do baú da conta (`0` quando falta carteira), sem consultar itens.
pub(super) async fn moeda_do_bau(pool: &PgPool, account_id: AccountId) -> Result<i64, StoreError> {
    let conta = conta_bigint(account_id)?;
    let coin: Option<i64> =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(conta)
            .fetch_optional(pool)
            .await
            .map_err(|e| map_erro_sql(&e))?;
    Ok(coin.unwrap_or(0))
}

/// Lê só o item de um slot do baú, sem consultar moeda nem outros slots.
pub(super) async fn item_do_bau(
    pool: &PgPool,
    account_id: AccountId,
    slot: u8,
) -> Result<Option<ItemBau>, StoreError> {
    let conta = conta_bigint(account_id)?;
    let linha = sqlx::query(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.vault_item
          WHERE account_id = $1 AND slot = $2",
    )
    .bind(conta)
    .bind(i16::from(slot))
    .fetch_optional(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    linha.as_ref().map(item_bau_de_linha).transpose()
}

/// Lê a moeda e os itens do baú em uma única consulta, no mesmo snapshot.
pub(super) async fn bau_da_conta(
    pool: &PgPool,
    account_id: AccountId,
) -> Result<BauDeConta, StoreError> {
    let conta = conta_bigint(account_id)?;
    let linhas = sqlx::query(
        "SELECT w.coin AS coin,
                v.slot AS slot, v.item_index AS item_index, v.qty AS qty,
                v.refine AS refine, v.ancient AS ancient, v.gem_effect AS gem_effect,
                v.gem_value AS gem_value, v.flags AS flags
           FROM (SELECT $1::BIGINT AS account_id) AS p
           LEFT JOIN game.account_wallet AS w ON w.account_id = p.account_id
           LEFT JOIN game.vault_item AS v ON v.account_id = p.account_id
          ORDER BY v.slot",
    )
    .bind(conta)
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut coin = 0i64;
    let mut itens = Vec::new();
    for linha in &linhas {
        let moeda: Option<i64> = linha.try_get("coin").map_err(|e| map_erro_sql(&e))?;
        if let Some(valor) = moeda {
            coin = valor;
        }
        let slot: Option<i16> = linha.try_get("slot").map_err(|e| map_erro_sql(&e))?;
        if slot.is_some() {
            itens.push(item_bau_de_linha(linha)?);
        }
    }
    Ok(BauDeConta { coin, itens })
}
