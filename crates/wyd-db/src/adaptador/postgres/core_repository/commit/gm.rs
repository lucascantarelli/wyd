//! Transação dos comandos de GM (ferramenta de teste).
//!
//! Aplica somente os campos presentes em [`GmAjuste`], trava sessão e
//! personagem pelo mesmo caminho das outras escritas e incrementa a versão.

use super::super::erros::map_erro_sql;
use super::bau::travar_sessao_e_personagem;
use super::recompensa::gravar_mudanca_de_item;
use crate::adaptador::postgres::personagem;
use sqlx::{PgConnection, PgPool};
use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn aplicar(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem_id: CharacterId,
    ajuste: &GmAjuste,
) -> Result<(), StoreError> {
    if ajuste.vazio() {
        return Ok(());
    }
    let mut tx = super::abrir(pool).await?;
    let resultado = aplicar_tx(&mut tx, sessao, conta, personagem_id, ajuste).await;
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
    ajuste: &GmAjuste,
) -> Result<(), StoreError> {
    let (_sid, aid, _coin) = travar_sessao_e_personagem(conn, sessao, conta, personagem_id).await?;
    let cid = i64::try_from(personagem_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
    if ajuste.level.is_some()
        || ajuste.exp.is_some()
        || ajuste.coin.is_some()
        || ajuste.magic.is_some()
        || ajuste.learned_skill_mask.is_some()
        || ajuste.score_bonus.is_some()
        || ajuste.special_bonus.is_some()
        || ajuste.skill_bonus.is_some()
        || ajuste.critical.is_some()
        || ajuste.save_mana.is_some()
    {
        let linhas = sqlx::query(
            "UPDATE game.character
                SET level = COALESCE($3, level),
                    exp = COALESCE($4, exp),
                    coin = COALESCE($5, coin),
                    magic = COALESCE($6, magic),
                    learned_skill_mask = COALESCE($7, learned_skill_mask),
                    score_bonus = COALESCE($8, score_bonus),
                    special_bonus = COALESCE($9, special_bonus),
                    skill_bonus = COALESCE($10, skill_bonus),
                    critical = COALESCE($11, critical),
                    save_mana = COALESCE($12, save_mana)
              WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
        )
        .bind(cid)
        .bind(aid)
        .bind(ajuste.level)
        .bind(ajuste.exp)
        .bind(ajuste.coin)
        .bind(ajuste.magic)
        .bind(ajuste.learned_skill_mask)
        .bind(ajuste.score_bonus)
        .bind(ajuste.special_bonus)
        .bind(ajuste.skill_bonus)
        .bind(ajuste.critical)
        .bind(ajuste.save_mana)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?
        .rows_affected();
        if linhas != 1 {
            return Err(StoreError::VersionConflict);
        }
    }
    if ajuste.hp.is_some() || ajuste.mp.is_some() {
        sqlx::query(
            "UPDATE game.character_status
                SET hp = COALESCE($2, hp), mp = COALESCE($3, mp)
              WHERE character_id = $1",
        )
        .bind(cid)
        .bind(ajuste.hp)
        .bind(ajuste.mp)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    }
    if ajuste.strength.is_some()
        || ajuste.intelligence.is_some()
        || ajuste.dexterity.is_some()
        || ajuste.constitution.is_some()
        || ajuste.ac.is_some()
        || ajuste.damage.is_some()
        || ajuste.attack_run.is_some()
    {
        sqlx::query(
            "UPDATE game.character_scores
                SET base_str = COALESCE($2, base_str),
                    current_str = COALESCE($2, current_str),
                    base_int = COALESCE($3, base_int),
                    current_int = COALESCE($3, current_int),
                    base_dex = COALESCE($4, base_dex),
                    current_dex = COALESCE($4, current_dex),
                    base_con = COALESCE($5, base_con),
                    current_con = COALESCE($5, current_con),
                    base_ac = COALESCE($6, base_ac),
                    current_ac = COALESCE($6, current_ac),
                    base_damage = COALESCE($7, base_damage),
                    current_damage = COALESCE($7, current_damage),
                    base_attack_run = COALESCE($8, base_attack_run),
                    current_attack_run = COALESCE($8, current_attack_run)
              WHERE character_id = $1",
        )
        .bind(cid)
        .bind(ajuste.strength)
        .bind(ajuste.intelligence)
        .bind(ajuste.dexterity)
        .bind(ajuste.constitution)
        .bind(ajuste.ac)
        .bind(ajuste.damage)
        .bind(ajuste.attack_run)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    }
    if let Some(especiais) = ajuste.special {
        sqlx::query(
            "INSERT INTO game.character_special
                (character_id, special_1, special_2, special_3, special_4)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (character_id) DO UPDATE SET
                special_1 = EXCLUDED.special_1,
                special_2 = EXCLUDED.special_2,
                special_3 = EXCLUDED.special_3,
                special_4 = EXCLUDED.special_4",
        )
        .bind(cid)
        .bind(especiais[0])
        .bind(especiais[1])
        .bind(especiais[2])
        .bind(especiais[3])
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    }
    if let Some(cp) = ajuste.cp {
        sqlx::query(
            "INSERT INTO game.character_chaos (character_id, cp)
             VALUES ($1, $2)
             ON CONFLICT (character_id) DO UPDATE SET cp = EXCLUDED.cp",
        )
        .bind(cid)
        .bind(cp)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    }
    if let Some(item) = &ajuste.item {
        gravar_mudanca_de_item(
            conn,
            cid,
            i16::from(item.slot),
            item.expected.as_ref(),
            item.after.as_ref(),
        )
        .await?;
    }
    personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    Ok(())
}
