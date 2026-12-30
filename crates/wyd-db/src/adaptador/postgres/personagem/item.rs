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

/// Consome uma unidade do item no slot (decrementa ou apaga quando chega a zero).
///
/// Devolve o item que ocupava o slot e o item gravado depois do consumo (`None`
/// quando o slot foi apagado); `None` direto quando o item esperado não estava lá.
pub(crate) async fn character_item_consumir(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
    item_index: i16,
) -> Result<Option<(ItemResumo, Option<ItemResumo>)>, sqlx::Error> {
    let atualizado = sqlx::query(
        "UPDATE game.character_item
            SET qty = qty - 1
          WHERE character_id = $1 AND slot = $2 AND item_index = $3 AND qty > 1
      RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(character_id)
    .bind(slot)
    .bind(i32::from(item_index))
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(linha) = atualizado {
        let resultado = item_de_linha(&linha)?;
        let esperado = ItemResumo {
            qty: resultado.qty + 1,
            ..resultado
        };
        return Ok(Some((esperado, Some(resultado))));
    }
    let removido = sqlx::query(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2 AND item_index = $3 AND qty = 1
      RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(character_id)
    .bind(slot)
    .bind(i32::from(item_index))
    .fetch_optional(&mut *conn)
    .await?;
    match removido {
        Some(linha) => Ok(Some((item_de_linha(&linha)?, None))),
        None => Ok(None),
    }
}

/// Remove o item do slot e devolve o que foi apagado.
pub(crate) async fn character_item_deletar_retornando(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
) -> Result<Option<ItemResumo>, sqlx::Error> {
    let linha = sqlx::query(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2
      RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(character_id)
    .bind(slot)
    .fetch_optional(&mut *conn)
    .await?;
    linha.as_ref().map(item_de_linha).transpose()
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
