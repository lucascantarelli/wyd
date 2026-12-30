use sqlx::{PgConnection, Row};

/// Status vital atualizado isoladamente (`SaveCharacterHp`/`SaveCharacterMp`).
#[derive(Clone, Copy)]
pub(crate) enum StatusVital {
    Hp,
    Mp,
}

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

/// Estado mínimo do personagem travado para a seleção.
pub(crate) struct CharacterSelectionRow {
    pub(crate) account_id: i64,
    pub(crate) deleted: bool,
}

/// Trava o personagem e devolve conta e exclusão para a seleção.
pub(crate) async fn character_selection_state(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterSelectionRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT account_id, (deleted_at IS NOT NULL) AS deleted\n           FROM game.character\n          WHERE id = $1\n          FOR UPDATE",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(CharacterSelectionRow {
                account_id: line.try_get("account_id")?,
                deleted: line.try_get("deleted")?,
            })
        })
        .transpose()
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
    found.map(fns::character_from_row).transpose()
}

mod arch;
pub(crate) use arch::estado_arch;
mod bau;
pub(crate) use bau::*;
mod comercio;
pub(crate) use comercio::*;
mod fns;
pub(crate) use fns::*;
mod item;
pub(crate) use item::*;
mod lista;
pub(crate) use lista::personagens_por_conta;
mod premio;
pub(crate) use premio::*;
mod quest;
pub(crate) use quest::*;
mod recompensa;
pub(crate) use recompensa::*;
