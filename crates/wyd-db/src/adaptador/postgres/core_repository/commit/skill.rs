//! Transação do `_MSG_ApplyBonus` tipo 2: skill aprendida, ouro, score e maestria.
//!
//! Trava sessão e personagem pelo mesmo caminho das outras escritas, faz CAS dos
//! campos de `game.character` (`learned_skill_mask`, `skill_bonus`, `coin`),
//! atualiza `game.character_scores` correntes, faz upsert da maestria em
//! `game.character_skill` e incrementa a versão ao final.

use super::super::erros::map_erro_sql;
use super::bau::travar_sessao_e_personagem;
use crate::adaptador::postgres::personagem;
use sqlx::{PgConnection, PgPool};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn aplicar(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem_id: CharacterId,
    alteracao: &AlteracaoDeSkill,
) -> Result<(), StoreError> {
    let mut tx = super::abrir(pool).await?;
    let resultado = aplicar_tx(&mut tx, sessao, conta, personagem_id, alteracao).await;
    match resultado {
        Ok(()) => {
            tx.commit().await.map_err(|e| map_erro_sql(&e))?;
            Ok(())
        }
        Err(erro) => {
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

async fn aplicar_tx(
    conn: &mut PgConnection,
    sessao: SessionId,
    conta: AccountId,
    personagem_id: CharacterId,
    alteracao: &AlteracaoDeSkill,
) -> Result<(), StoreError> {
    let (_sid, aid, _coin) = travar_sessao_e_personagem(conn, sessao, conta, personagem_id).await?;
    let cid = i64::try_from(personagem_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
    let linhas = sqlx::query(
        "UPDATE game.character
            SET learned_skill_mask = $3,
                skill_bonus = $4,
                coin = $5
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL
            AND learned_skill_mask = $6 AND skill_bonus = $7 AND coin = $8",
    )
    .bind(cid)
    .bind(aid)
    .bind(alteracao.learned_skill_mask_after)
    .bind(alteracao.skill_bonus_after)
    .bind(alteracao.coin_after)
    .bind(alteracao.learned_skill_mask_expected)
    .bind(alteracao.skill_bonus_expected)
    .bind(alteracao.coin_expected)
    .execute(&mut *conn)
    .await
    .map_err(|e| map_erro_sql(&e))?
    .rows_affected();
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    let score = &alteracao.current_score;
    let atualizadas = sqlx::query(
        "UPDATE game.character_scores
            SET current_ac = $2,
                current_damage = $3,
                current_attack_run = $4,
                current_direction = $5,
                current_chaos_rate = $6,
                current_str = $7,
                current_int = $8,
                current_dex = $9,
                current_con = $10
          WHERE character_id = $1",
    )
    .bind(cid)
    .bind(score.ac)
    .bind(score.damage)
    .bind(i16::from(score.attack_run))
    .bind(i16::from(score.direction))
    .bind(i16::from(score.chaos_rate))
    .bind(score.strength)
    .bind(score.intelligence)
    .bind(score.dexterity)
    .bind(score.constitution)
    .execute(&mut *conn)
    .await
    .map_err(|e| map_erro_sql(&e))?
    .rows_affected();
    if atualizadas != 1 {
        return Err(StoreError::VersionConflict);
    }
    sqlx::query(
        "INSERT INTO game.character_skill (character_id, skill_index, mastery)
         VALUES ($1, $2, $3)
         ON CONFLICT (character_id, skill_index) DO UPDATE
            SET mastery = GREATEST(game.character_skill.mastery, EXCLUDED.mastery)",
    )
    .bind(cid)
    .bind(alteracao.skill_index)
    .bind(alteracao.mastery)
    .execute(&mut *conn)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let atualizadas = personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if atualizadas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(())
}
