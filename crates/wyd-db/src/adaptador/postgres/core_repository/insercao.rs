//! SQL de inserção do personagem novo: linha principal, satélites 1:1 e itens.

use sqlx::PgConnection;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::erros::map_erro_sql;
use super::personagem::PersonagemNovo;

/// Insere a linha principal; `arch_of_id` marcado cria um Arch vinculado ao Mortal.
pub(super) async fn inserir_personagem(
    conn: &mut PgConnection,
    account_id: i64,
    novo: &PersonagemNovo,
    arch_of_id: Option<i64>,
) -> Result<i64, StoreError> {
    let tier = if arch_of_id.is_some() {
        "arch"
    } else {
        "mortal"
    };
    let content_version: i16 =
        sqlx::query_scalar("SELECT id FROM content.content_version ORDER BY id LIMIT 1")
            .fetch_optional(&mut *conn)
            .await
            .map_err(|erro| map_erro_sql(&erro))?
            .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    sqlx::query_scalar(
        "INSERT INTO game.character \
            (account_id, slot, name, class, tier, level, exp, coin, magic, \
             learned_skill_mask, score_bonus, special_bonus, skill_bonus, \
             critical, save_mana, recall_x, recall_y, content_version, pos_x, pos_y, \
             arch_of_id) \
         VALUES ($1, $2, $3, $4, $5, 1, 0, $6, $7, $8, $9, $10, $11, $12, $13, $14, \
                 $15, $16, $17, $18, $19) \
         RETURNING id",
    )
    .bind(account_id)
    .bind(novo.slot)
    .bind(&novo.nome)
    .bind(novo.classe)
    .bind(tier)
    .bind(novo.coin)
    .bind(novo.magic)
    .bind(novo.learned_skill_mask)
    .bind(novo.score_bonus)
    .bind(novo.special_bonus)
    .bind(novo.skill_bonus)
    .bind(novo.critical)
    .bind(novo.save_mana)
    .bind(novo.recall_x)
    .bind(novo.recall_y)
    .bind(content_version)
    .bind(novo.pos_x)
    .bind(novo.pos_y)
    .bind(arch_of_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|erro| map_erro_sql(&erro))
}

/// Grava os satélites 1:1 e o inventário inicial do personagem novo.
pub(super) async fn inserir_satelites_e_itens(
    conn: &mut PgConnection,
    character_id: i64,
    novo: &PersonagemNovo,
) -> Result<(), StoreError> {
    sqlx::query(
        "INSERT INTO game.character_status
            (character_id, hp, mp, hp_max, mp_max, regen_hp, regen_mp,
             resist_fire, resist_ice, resist_thunder, resist_magic)
         VALUES ($1, $2, $3, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(character_id)
    .bind(novo.hp_max)
    .bind(novo.mp_max)
    .bind(novo.regen_hp)
    .bind(novo.regen_mp)
    .bind(novo.resist[0])
    .bind(novo.resist[1])
    .bind(novo.resist[2])
    .bind(novo.resist[3])
    .execute(&mut *conn)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;
    sqlx::query(
        "INSERT INTO game.character_scores
            (character_id, base_ac, base_damage, base_attack_run, base_direction,
             base_chaos_rate, base_str, base_int, base_dex, base_con,
             current_ac, current_damage, current_attack_run, current_direction,
             current_chaos_rate, current_str, current_int, current_dex, current_con)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                 $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(character_id)
    .bind(novo.ac)
    .bind(novo.damage)
    .bind(novo.attack_run)
    .bind(novo.direction)
    .bind(novo.chaos_rate)
    .bind(novo.forca)
    .bind(novo.inteligencia)
    .bind(novo.destreza)
    .bind(novo.constituicao)
    .execute(&mut *conn)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;
    sqlx::query(
        "INSERT INTO game.character_special
            (character_id, special_1, special_2, special_3, special_4)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(character_id)
    .bind(novo.special[0])
    .bind(novo.special[1])
    .bind(novo.special[2])
    .bind(novo.special[3])
    .execute(&mut *conn)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;
    sqlx::query(
        "INSERT INTO game.character_short_skill
            (character_id, slot_1, slot_2, slot_3, slot_4)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(character_id)
    .bind(novo.short_skill[0])
    .bind(novo.short_skill[1])
    .bind(novo.short_skill[2])
    .bind(novo.short_skill[3])
    .execute(&mut *conn)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;
    for item in &novo.itens {
        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(character_id)
        .bind(item.slot)
        .bind(item.item_index)
        .bind(item.qty)
        .execute(&mut *conn)
        .await
        .map_err(|erro| map_erro_sql(&erro))?;
    }
    Ok(())
}
