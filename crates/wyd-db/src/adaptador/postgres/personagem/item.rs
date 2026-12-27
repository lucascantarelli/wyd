//! Leitura e gravação de `ItemResumo` em `game.character_item`/`game.vault_item`.
//!
//! O mapeamento e os binds ficam num lugar só para que `flags`, metadado de persistência
//! fora do fio, não divirjam entre leitura, inserção e atualização.

use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use wyd_core::modelo::personagem::ItemResumo;

fn u8_de_i16(valor: i16) -> u8 {
    u8::try_from(valor).unwrap_or(0)
}

/// Converte uma linha com `item_index, qty, refine, ancient, gem_effect, gem_value, flags`.
pub(crate) fn item_de_linha(linha: &PgRow) -> Result<ItemResumo, sqlx::Error> {
    let item_index: i32 = linha.try_get("item_index")?;
    let refine: i16 = linha.try_get("refine")?;
    let gem_effect: i16 = linha.try_get("gem_effect")?;
    let gem_value: i16 = linha.try_get("gem_value")?;
    Ok(ItemResumo {
        index: i16::try_from(item_index).unwrap_or(0),
        qty: linha.try_get("qty")?,
        refine: u8_de_i16(refine),
        ancient: linha.try_get("ancient")?,
        gem_effect: u8_de_i16(gem_effect),
        gem_value: u8_de_i16(gem_value),
        flags: linha.try_get("flags")?,
    })
}

/// Insere um item no slot do personagem gravando todos os campos, inclusive `flags`.
pub(crate) async fn inserir_item_personagem(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
    item: &ItemResumo,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_item
                (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(character_id)
    .bind(slot)
    .bind(i32::from(item.index))
    .bind(item.qty)
    .bind(i16::from(item.refine))
    .bind(item.ancient)
    .bind(i16::from(item.gem_effect))
    .bind(i16::from(item.gem_value))
    .bind(item.flags)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Insere um item no slot do baú gravando todos os campos, inclusive `flags`.
pub(crate) async fn inserir_item_bau(
    conn: &mut PgConnection,
    account_id: i64,
    slot: i16,
    item: &ItemResumo,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.vault_item
                (account_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(account_id)
    .bind(slot)
    .bind(i32::from(item.index))
    .bind(item.qty)
    .bind(i16::from(item.refine))
    .bind(item.ancient)
    .bind(i16::from(item.gem_effect))
    .bind(i16::from(item.gem_value))
    .bind(item.flags)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Atualiza um item existente do personagem gravando todos os campos, inclusive `flags`.
pub(crate) async fn atualizar_item_personagem(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
    item: &ItemResumo,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE game.character_item
            SET item_index = $3,
                qty = $4,
                refine = $5,
                ancient = $6,
                gem_effect = $7,
                gem_value = $8,
                flags = $9
          WHERE character_id = $1 AND slot = $2",
    )
    .bind(character_id)
    .bind(slot)
    .bind(i32::from(item.index))
    .bind(item.qty)
    .bind(i16::from(item.refine))
    .bind(item.ancient)
    .bind(i16::from(item.gem_effect))
    .bind(i16::from(item.gem_value))
    .bind(item.flags)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}
