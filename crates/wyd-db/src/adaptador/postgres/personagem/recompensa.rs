//! SQL da recompensa ao matar (`SaveCharacterReward`).
//!
//! O chamador já abriu a transação e travou a sessão; aqui a linha de
//! `game.character` é travada, depois os slots de `game.character_item`.

use sqlx::{PgConnection, Row};
use wyd_core::modelo::recompensa::BonusDeNivel;

/// Estado da linha de `game.character` travada para a recompensa.
pub(crate) struct CharacterRewardRow {
    pub(crate) account_id: i64,
    pub(crate) deleted: bool,
    pub(crate) level: i32,
    pub(crate) exp: i64,
    pub(crate) coin: i64,
    pub(crate) class: i16,
    pub(crate) base_str: i16,
    pub(crate) base_int: i16,
    pub(crate) base_dex: i16,
}

/// Trava a linha do personagem e devolve conta, exclusão, nível, EXP e moeda.
pub(crate) async fn character_reward_lock(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterRewardRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT c.account_id, (c.deleted_at IS NOT NULL) AS deleted, c.level, c.exp, c.coin,
                c.class,
                COALESCE(s.base_str, 0)::smallint AS base_str,
                COALESCE(s.base_int, 0)::smallint AS base_int,
                COALESCE(s.base_dex, 0)::smallint AS base_dex
           FROM game.character c
           LEFT JOIN game.character_scores s ON s.character_id = c.id
          WHERE c.id = $1
          FOR UPDATE OF c",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|linha| {
            Ok(CharacterRewardRow {
                account_id: linha.try_get("account_id")?,
                deleted: linha.try_get("deleted")?,
                level: linha.try_get("level")?,
                exp: linha.try_get("exp")?,
                coin: linha.try_get("coin")?,
                class: linha.try_get("class")?,
                base_str: linha.try_get("base_str")?,
                base_int: linha.try_get("base_int")?,
                base_dex: linha.try_get("base_dex")?,
            })
        })
        .transpose()
}

/// Estado da linha de `game.character_chaos` travada para a morte/recompensa.
pub(crate) struct CharacterChaosRow {
    pub(crate) cp: i16,
    pub(crate) cur_kill: i16,
    pub(crate) tot_kill: i32,
}

/// Trava a linha de chaos do personagem e devolve CP/streaks; ausência vira `None`.
pub(crate) async fn character_chaos_lock(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterChaosRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT cp, cur_kill, tot_kill
           FROM game.character_chaos
          WHERE character_id = $1
          FOR UPDATE",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|linha| {
            Ok(CharacterChaosRow {
                cp: linha.try_get("cp")?,
                cur_kill: linha.try_get("cur_kill")?,
                tot_kill: linha.try_get("tot_kill")?,
            })
        })
        .transpose()
}

/// Grava CP e streaks no registro 1:1, criando-o quando ainda não existe.
pub(crate) async fn character_chaos_upsert(
    conn: &mut PgConnection,
    character_id: i64,
    cp: i16,
    cur_kill: i16,
    tot_kill: i32,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_chaos (character_id, cp, cur_kill, tot_kill)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (character_id) DO UPDATE
            SET cp = EXCLUDED.cp,
                cur_kill = EXCLUDED.cur_kill,
                tot_kill = EXCLUDED.tot_kill",
    )
    .bind(character_id)
    .bind(cp)
    .bind(cur_kill)
    .bind(tot_kill)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}

/// Grava os bônus de nível do Mortal e o AC com CAS dos valores esperados.
pub(crate) async fn character_bonus_update(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
    bonus: &BonusDeNivel,
) -> Result<u64, sqlx::Error> {
    let linhas = sqlx::query(
        "UPDATE game.character
            SET score_bonus = $3, special_bonus = $4, skill_bonus = $5
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL
            AND score_bonus = $6 AND special_bonus = $7 AND skill_bonus = $8",
    )
    .bind(character_id)
    .bind(account_id)
    .bind(bonus.score_bonus_after)
    .bind(bonus.special_bonus_after)
    .bind(bonus.skill_bonus_after)
    .bind(bonus.score_bonus_expected)
    .bind(bonus.special_bonus_expected)
    .bind(bonus.skill_bonus_expected)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if linhas != 1 {
        return Ok(0);
    }
    let linhas = sqlx::query(
        "UPDATE game.character_scores
            SET base_ac = $2, current_ac = $3
          WHERE character_id = $1 AND base_ac = $4 AND current_ac = $5",
    )
    .bind(character_id)
    .bind(bonus.base_ac_after)
    .bind(bonus.current_ac_after)
    .bind(bonus.base_ac_expected)
    .bind(bonus.current_ac_expected)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if linhas != 1 {
        return Ok(0);
    }
    Ok(linhas)
}

/// Grava nível, EXP e moeda e incrementa a versão do personagem.
pub(crate) async fn character_reward_update(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
    level: i32,
    exp: i64,
    coin: i64,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE game.character
            SET level = $3, exp = $4, coin = $5, version = version + 1
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .bind(level)
    .bind(exp)
    .bind(coin)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}
