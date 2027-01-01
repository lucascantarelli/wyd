//! Gravação atômica da recompensa ao matar: EXP, nível, ouro, drops e chaos/streaks.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use super::comercio::map_item_error;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::recompensa::{ChaosSave, CharacterRewardSave};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn salvar_recompensa(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: &CharacterRewardSave,
) -> Result<i64, StoreError> {
    let sid = i64_de_u64(session_id.get()).ok_or(StoreError::NotFound)?;
    let sessao = sessao::session_lock(conn, sid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let Some(sessao) = sessao else {
        return Err(StoreError::NotFound);
    };
    let Some(aid) = i64_de_u64(account_id.get()) else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    };
    if sessao.account_id != aid {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if sessao.released {
        return Err(StoreError::VersionConflict);
    }
    let Some(cid) = i64_de_u64(character_id.get()) else {
        return Err(StoreError::VersionConflict);
    };
    if sessao.character_id != Some(cid) {
        return Err(StoreError::VersionConflict);
    }
    let linha = personagem::character_reward_lock(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let Some(linha) = linha else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        ));
    };
    if linha.account_id != aid {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterOtherAccount,
        ));
    }
    if linha.deleted {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterDeleted,
        ));
    }
    if linha.level != save.level_expected
        || linha.exp != save.exp_expected
        || linha.coin != save.coin_expected
    {
        return Err(StoreError::VersionConflict);
    }
    for mudanca in &save.items {
        let slot = 16i16 + i16::from(mudanca.slot);
        gravar_mudanca_de_item(
            conn,
            cid,
            slot,
            mudanca.expected_item.as_ref(),
            mudanca.after_item.as_ref(),
        )
        .await?;
    }
    if let Some(mudanca) = &save.equip {
        gravar_mudanca_de_item(
            conn,
            cid,
            i16::from(mudanca.slot),
            mudanca.expected_item.as_ref(),
            mudanca.after_item.as_ref(),
        )
        .await?;
    }
    if let Some(chaos) = &save.chaos {
        gravar_chaos(conn, cid, chaos).await?;
    }
    personagem::entregar_premios_de_nivel(
        conn,
        personagem::PedidoDePremio {
            character_id: cid,
            account_id: linha.account_id,
            class_id: linha.class,
            level_expected: save.level_expected,
            level_after: save.level_after,
            forca: linha.base_str,
            inteligencia: linha.base_int,
            destreza: linha.base_dex,
        },
    )
    .await
    .map_err(|e| map_erro_sql(&e))?;
    if let Some(bonus) = &save.bonus_de_nivel {
        let alteradas = personagem::character_bonus_update(conn, cid, aid, bonus)
            .await
            .map_err(|e| map_erro_sql(&e))?;
        if alteradas != 1 {
            return Err(StoreError::VersionConflict);
        }
    }
    let alteradas = personagem::character_reward_update(
        conn,
        cid,
        aid,
        save.level_after,
        save.exp_after,
        save.coin_after,
    )
    .await
    .map_err(|e| map_erro_sql(&e))?;
    if alteradas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(sid)
}

pub(super) async fn gravar_mudanca_de_item(
    conn: &mut PgConnection,
    cid: i64,
    slot: i16,
    esperado: Option<&ItemResumo>,
    depois: Option<&ItemResumo>,
) -> Result<(), StoreError> {
    let atual = personagem::character_item_lock(conn, cid, slot)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let esperado_ok = match (esperado, &atual) {
        (None, None) => true,
        (Some(esperado), Some(encontrado)) => esperado == encontrado,
        _ => false,
    };
    if !esperado_ok {
        return Err(StoreError::VersionConflict);
    }
    match depois {
        Some(depois) => {
            if atual.is_some() {
                let alteradas = personagem::atualizar_item_personagem(conn, cid, slot, depois)
                    .await
                    .map_err(|e| map_item_error(&e))?;
                if alteradas != 1 {
                    return Err(StoreError::VersionConflict);
                }
            } else {
                personagem::inserir_item_personagem(conn, cid, slot, depois)
                    .await
                    .map_err(|e| map_item_error(&e))?;
            }
        }
        None => {
            let removidas = personagem::character_trade_item_delete(conn, cid, slot)
                .await
                .map_err(|e| map_erro_sql(&e))?;
            if removidas != 1 {
                return Err(StoreError::VersionConflict);
            }
        }
    }
    Ok(())
}

async fn gravar_chaos(
    conn: &mut PgConnection,
    character_id: i64,
    chaos: &ChaosSave,
) -> Result<(), StoreError> {
    let atual = personagem::character_chaos_lock(conn, character_id)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let (cp, cur_kill, tot_kill) = atual.map_or((0, 0, 0), |linha| {
        (linha.cp, linha.cur_kill, linha.tot_kill)
    });
    if cp != chaos.cp_expected
        || cur_kill != i16::from(chaos.cur_kill_expected)
        || tot_kill != i32::from(chaos.tot_kill_expected)
    {
        return Err(StoreError::VersionConflict);
    }
    personagem::character_chaos_upsert(
        conn,
        character_id,
        chaos.cp_after,
        i16::from(chaos.cur_kill_after),
        i32::from(chaos.tot_kill_after),
    )
    .await
    .map_err(|e| map_erro_sql(&e))?;
    Ok(())
}
