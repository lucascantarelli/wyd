use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

/// Destino do efeito de item ou nível.
pub(crate) struct CharacterDestination {
    pub(crate) deleted: bool,
    pub(crate) blocked: bool,
    pub(crate) level: i32,
}

/// Linha de `game.character` lida para o snapshot.
pub(crate) struct CharacterRow {
    pub(crate) id: i64,
    pub(crate) account_id: i64,
    pub(crate) name: String,
    pub(crate) class: i16,
    pub(crate) tier: String,
    pub(crate) level: i32,
    pub(crate) exp: i64,
    pub(crate) coin: i64,
    pub(crate) magic: i32,
    pub(crate) learned_skill_mask: i64,
    pub(crate) score_bonus: i32,
    pub(crate) special_bonus: i32,
    pub(crate) skill_bonus: i32,
    pub(crate) critical: i16,
    pub(crate) save_mana: i16,
    pub(crate) recall_x: Option<i16>,
    pub(crate) recall_y: Option<i16>,
    pub(crate) pos_x: Option<i16>,
    pub(crate) pos_y: Option<i16>,
    pub(crate) content_version: i16,
    pub(crate) version: i64,
    pub(crate) deleted_at_millis: Option<i64>,
}

/// Estado do personagem que o lote de save atualiza por CAS.
pub(crate) struct CharacterSaveRow {
    pub(crate) character_id: i64,
    pub(crate) account_id: i64,
    pub(crate) expected_version: i64,
    pub(crate) level: i32,
    pub(crate) exp: i64,
    pub(crate) coin: i64,
    pub(crate) magic: i32,
    pub(crate) learned_skill_mask: i64,
    pub(crate) score_bonus: i32,
    pub(crate) special_bonus: i32,
    pub(crate) skill_bonus: i32,
    pub(crate) critical: i16,
    pub(crate) save_mana: i16,
    pub(crate) position: Option<(i16, i16)>,
}

/// Valores de `game.character_status` no lote.
pub(crate) struct StatusSaveRow {
    pub(crate) hp: i32,
    pub(crate) mp: i32,
    pub(crate) hp_max: i32,
    pub(crate) mp_max: i32,
    pub(crate) pvp_points: i32,
    pub(crate) regen_hp: i16,
    pub(crate) regen_mp: i16,
    pub(crate) resist_fire: i16,
    pub(crate) resist_ice: i16,
    pub(crate) resist_thunder: i16,
    pub(crate) resist_magic: i16,
}

/// Valores de `game.character_scores` no lote.
pub(crate) struct ScoresSaveRow {
    pub(crate) base_ac: i32,
    pub(crate) base_damage: i32,
    pub(crate) base_attack_run: i16,
    pub(crate) base_direction: i16,
    pub(crate) base_chaos_rate: i16,
    pub(crate) base_str: i16,
    pub(crate) base_int: i16,
    pub(crate) base_dex: i16,
    pub(crate) base_con: i16,
    pub(crate) current_ac: i32,
    pub(crate) current_damage: i32,
    pub(crate) current_attack_run: i16,
    pub(crate) current_direction: i16,
    pub(crate) current_chaos_rate: i16,
    pub(crate) current_str: i16,
    pub(crate) current_int: i16,
    pub(crate) current_dex: i16,
    pub(crate) current_con: i16,
}

/// Valores de `game.character_special` no lote.
pub(crate) struct SpecialSaveRow {
    pub(crate) special_1: i32,
    pub(crate) special_2: i32,
    pub(crate) special_3: i32,
    pub(crate) special_4: i32,
}

/// Valores de `game.character_short_skill` no lote.
pub(crate) struct ShortSkillSaveRow {
    pub(crate) slot_1: i16,
    pub(crate) slot_2: i16,
    pub(crate) slot_3: i16,
    pub(crate) slot_4: i16,
}

/// Lê o personagem pela chave `(id, account_id)`, ignorando excluído.
pub(crate) async fn character_load(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
) -> Result<Option<CharacterRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, account_id, name, class, tier, level, exp, coin, magic,\n                learned_skill_mask, score_bonus, special_bonus, skill_bonus, critical, save_mana,\n                recall_x, recall_y, pos_x, pos_y, content_version, version,\n                (extract(epoch FROM deleted_at) * 1000)::bigint AS deleted_at_millis\n           FROM game.character\n          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await?;
    found.map(character_from_row).transpose()
}

fn character_from_row(line: PgRow) -> Result<CharacterRow, sqlx::Error> {
    Ok(CharacterRow {
        id: line.try_get("id")?,
        account_id: line.try_get("account_id")?,
        name: line.try_get("name")?,
        class: line.try_get("class")?,
        tier: line.try_get("tier")?,
        level: line.try_get("level")?,
        exp: line.try_get("exp")?,
        coin: line.try_get("coin")?,
        magic: line.try_get("magic")?,
        learned_skill_mask: line.try_get("learned_skill_mask")?,
        score_bonus: line.try_get("score_bonus")?,
        special_bonus: line.try_get("special_bonus")?,
        skill_bonus: line.try_get("skill_bonus")?,
        critical: line.try_get("critical")?,
        save_mana: line.try_get("save_mana")?,
        recall_x: line.try_get("recall_x")?,
        recall_y: line.try_get("recall_y")?,
        pos_x: line.try_get("pos_x")?,
        pos_y: line.try_get("pos_y")?,
        content_version: line.try_get("content_version")?,
        version: line.try_get("version")?,
        deleted_at_millis: line.try_get("deleted_at_millis")?,
    })
}

/// Versão atual do personagem, se ele existe na conta e não está excluído.
pub(crate) async fn character_version(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT version FROM game.character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Aplica o CAS da linha principal e devolve a versão nova, ou `None` quando não achou a esperada.
pub(crate) async fn character_apply_save(
    conn: &mut PgConnection,
    save: &CharacterSaveRow,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE game.character\n            SET level = $4, exp = $5, coin = $6, magic = $7,\n                learned_skill_mask = $8, score_bonus = $9, special_bonus = $10,\n                skill_bonus = $11, critical = $12, save_mana = $13,\n                pos_x = $14, pos_y = $15, version = version + 1\n          WHERE id = $1 AND account_id = $2 AND version = $3 AND deleted_at IS NULL\n      RETURNING version",
    )
    .bind(save.character_id)
    .bind(save.account_id)
    .bind(save.expected_version)
    .bind(save.level)
    .bind(save.exp)
    .bind(save.coin)
    .bind(save.magic)
    .bind(save.learned_skill_mask)
    .bind(save.score_bonus)
    .bind(save.special_bonus)
    .bind(save.skill_bonus)
    .bind(save.critical)
    .bind(save.save_mana)
    .bind(save.position.map(|p| p.0))
    .bind(save.position.map(|p| p.1))
    .fetch_optional(&mut *conn)
    .await
}

/// Atualiza a linha 1:1 de status; `0` significa que o personagem não tem a linha.
pub(crate) async fn character_status_update(
    conn: &mut PgConnection,
    character_id: i64,
    row: &StatusSaveRow,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_status (character_id, hp, mp, hp_max, mp_max, pvp_points,\n                regen_hp, regen_mp, resist_fire, resist_ice, resist_thunder, resist_magic)\n         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)\n         ON CONFLICT (character_id) DO UPDATE SET\n            hp = EXCLUDED.hp, mp = EXCLUDED.mp, hp_max = EXCLUDED.hp_max,\n            mp_max = EXCLUDED.mp_max, pvp_points = EXCLUDED.pvp_points,\n            regen_hp = EXCLUDED.regen_hp, regen_mp = EXCLUDED.regen_mp,\n            resist_fire = EXCLUDED.resist_fire, resist_ice = EXCLUDED.resist_ice,\n            resist_thunder = EXCLUDED.resist_thunder, resist_magic = EXCLUDED.resist_magic",
    )
    .bind(character_id)
    .bind(row.hp)
    .bind(row.mp)
    .bind(row.hp_max)
    .bind(row.mp_max)
    .bind(row.pvp_points)
    .bind(row.regen_hp)
    .bind(row.regen_mp)
    .bind(row.resist_fire)
    .bind(row.resist_ice)
    .bind(row.resist_thunder)
    .bind(row.resist_magic)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Atualiza a linha 1:1 de atributos.
pub(crate) async fn character_scores_update(
    conn: &mut PgConnection,
    character_id: i64,
    row: &ScoresSaveRow,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_scores (character_id, base_ac, base_damage, base_attack_run,\n                base_direction, base_chaos_rate, base_str, base_int, base_dex, base_con,\n                current_ac, current_damage, current_attack_run, current_direction,\n                current_chaos_rate, current_str, current_int, current_dex, current_con)\n         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)\n         ON CONFLICT (character_id) DO UPDATE SET\n            base_ac = EXCLUDED.base_ac, base_damage = EXCLUDED.base_damage,\n            base_attack_run = EXCLUDED.base_attack_run, base_direction = EXCLUDED.base_direction,\n            base_chaos_rate = EXCLUDED.base_chaos_rate, base_str = EXCLUDED.base_str,\n            base_int = EXCLUDED.base_int, base_dex = EXCLUDED.base_dex,\n            base_con = EXCLUDED.base_con, current_ac = EXCLUDED.current_ac,\n            current_damage = EXCLUDED.current_damage, current_attack_run = EXCLUDED.current_attack_run,\n            current_direction = EXCLUDED.current_direction, current_chaos_rate = EXCLUDED.current_chaos_rate,\n            current_str = EXCLUDED.current_str, current_int = EXCLUDED.current_int,\n            current_dex = EXCLUDED.current_dex, current_con = EXCLUDED.current_con",
    )
    .bind(character_id)
    .bind(row.base_ac)
    .bind(row.base_damage)
    .bind(row.base_attack_run)
    .bind(row.base_direction)
    .bind(row.base_chaos_rate)
    .bind(row.base_str)
    .bind(row.base_int)
    .bind(row.base_dex)
    .bind(row.base_con)
    .bind(row.current_ac)
    .bind(row.current_damage)
    .bind(row.current_attack_run)
    .bind(row.current_direction)
    .bind(row.current_chaos_rate)
    .bind(row.current_str)
    .bind(row.current_int)
    .bind(row.current_dex)
    .bind(row.current_con)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Atualiza a linha 1:1 de especiais.
pub(crate) async fn character_special_update(
    conn: &mut PgConnection,
    character_id: i64,
    row: &SpecialSaveRow,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_special (character_id, special_1, special_2, special_3, special_4)\n         VALUES ($1,$2,$3,$4,$5)\n         ON CONFLICT (character_id) DO UPDATE SET\n            special_1 = EXCLUDED.special_1, special_2 = EXCLUDED.special_2,\n            special_3 = EXCLUDED.special_3, special_4 = EXCLUDED.special_4",
    )
    .bind(character_id)
    .bind(row.special_1)
    .bind(row.special_2)
    .bind(row.special_3)
    .bind(row.special_4)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Atualiza a linha 1:1 de atalhos de habilidade.
pub(crate) async fn character_short_skill_update(
    conn: &mut PgConnection,
    character_id: i64,
    row: &ShortSkillSaveRow,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_short_skill (character_id, slot_1, slot_2, slot_3, slot_4)\n         VALUES ($1,$2,$3,$4,$5)\n         ON CONFLICT (character_id) DO UPDATE SET\n            slot_1 = EXCLUDED.slot_1, slot_2 = EXCLUDED.slot_2,\n            slot_3 = EXCLUDED.slot_3, slot_4 = EXCLUDED.slot_4",
    )
    .bind(character_id)
    .bind(row.slot_1)
    .bind(row.slot_2)
    .bind(row.slot_3)
    .bind(row.slot_4)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Conta, exclusão e bloqueio do personagem de destino.
pub(crate) async fn character_destination(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterDestination>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT (c.deleted_at IS NOT NULL) AS deleted,
                COALESCE(m.blocked, false) AS blocked,
                c.level
           FROM game.character c
           LEFT JOIN game.account_moderation m ON m.account_id = c.account_id
          WHERE c.id = $1",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(CharacterDestination {
                deleted: line.try_get("deleted")?,
                blocked: line.try_get("blocked")?,
                level: line.try_get("level")?,
            })
        })
        .transpose()
}

/// Grava o item concedido no slot reservado.
pub(crate) async fn character_item_insert(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
    item_index: i32,
    qty: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)\n         VALUES ($1, $2, $3, $4, 0, false, 0, 0, 0)\n         ON CONFLICT (character_id, slot) DO UPDATE SET\n            item_index = EXCLUDED.item_index, qty = EXCLUDED.qty",
    )
    .bind(character_id)
    .bind(slot)
    .bind(item_index)
    .bind(qty)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Soma nível respeitando o teto de `ck_character_nivel`, e invalida a versão lida.
pub(crate) async fn character_level_add(
    conn: &mut PgConnection,
    character_id: i64,
    delta: i32,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE game.character\n            SET level = LEAST(400, level + $2), version = version + 1\n          WHERE id = $1 AND deleted_at IS NULL\n      RETURNING level",
    )
    .bind(character_id)
    .bind(delta)
    .fetch_optional(&mut *conn)
    .await
}
