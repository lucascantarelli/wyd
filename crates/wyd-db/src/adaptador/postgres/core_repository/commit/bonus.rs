//! Transação do `_MSG_ApplyBonus` (tipos 0/1): pontos livres, atributos/especiais e status.
//!
//! Trava sessão e personagem pelo mesmo caminho das outras escritas, faz CAS dos
//! campos de `game.character` e incrementa a versão ao final.

use super::super::erros::map_erro_sql;
use super::bau::travar_sessao_e_personagem;
use crate::adaptador::postgres::personagem;
use sqlx::{PgConnection, PgPool};
use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn aplicar(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem_id: CharacterId,
    alteracao: &AlteracaoDeBonus,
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
    alteracao: &AlteracaoDeBonus,
) -> Result<(), StoreError> {
    let (_sid, aid, _coin) = travar_sessao_e_personagem(conn, sessao, conta, personagem_id).await?;
    let cid = i64::try_from(personagem_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
    let linhas = sqlx::query(
        "UPDATE game.character
            SET score_bonus = $3,
                special_bonus = $4
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL
            AND score_bonus = $5 AND special_bonus = $6",
    )
    .bind(cid)
    .bind(aid)
    .bind(alteracao.score_bonus_after)
    .bind(alteracao.special_bonus_after)
    .bind(alteracao.score_bonus_expected)
    .bind(alteracao.special_bonus_expected)
    .execute(&mut *conn)
    .await
    .map_err(|e| map_erro_sql(&e))?
    .rows_affected();
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    if let Some([forca, inteligencia, destreza, constituicao]) = alteracao.atributos {
        let atualizadas = sqlx::query(
            "UPDATE game.character_scores
                SET base_str = $2, current_str = $2,
                    base_int = $3, current_int = $3,
                    base_dex = $4, current_dex = $4,
                    base_con = $5, current_con = $5
              WHERE character_id = $1",
        )
        .bind(cid)
        .bind(forca)
        .bind(inteligencia)
        .bind(destreza)
        .bind(constituicao)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?
        .rows_affected();
        if atualizadas != 1 {
            return Err(StoreError::VersionConflict);
        }
    }
    if let Some(especiais) = alteracao.especial {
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
    if let Some([hp_max, mp_max]) = alteracao.vida_max {
        let atualizadas = sqlx::query(
            "UPDATE game.character_status SET hp_max = $2, mp_max = $3 WHERE character_id = $1",
        )
        .bind(cid)
        .bind(hp_max)
        .bind(mp_max)
        .execute(&mut *conn)
        .await
        .map_err(|e| map_erro_sql(&e))?
        .rows_affected();
        if atualizadas != 1 {
            return Err(StoreError::VersionConflict);
        }
    }
    let atualizadas = personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if atualizadas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(())
}
