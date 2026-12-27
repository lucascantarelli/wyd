//! Gravação atômica da troca de moeda e item do comércio de NPC.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::sessao::CharacterTradeSave;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn salvar_comercio(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    trade: &CharacterTradeSave,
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
    let linha = personagem::character_trade_lock(conn, cid)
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
    if linha.coin != trade.coin_expected {
        return Err(StoreError::VersionConflict);
    }
    let slot = i16::from(trade.slot);
    let atual = personagem::character_item_lock(conn, cid, slot)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let esperado_ok = match (&trade.expected_item, &atual) {
        (None, None) => true,
        (Some(esperado), Some(encontrado)) => esperado == encontrado,
        _ => false,
    };
    if !esperado_ok {
        return Err(StoreError::VersionConflict);
    }
    let alteradas = personagem::character_trade_coin_update(conn, cid, aid, trade.coin_after)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if alteradas != 1 {
        return Err(StoreError::VersionConflict);
    }
    match &trade.after_item {
        Some(depois) => {
            personagem::inserir_item_personagem(conn, cid, slot, depois)
                .await
                .map_err(|e| map_item_error(&e))?;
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
    Ok(sid)
}

pub(super) fn map_item_error(erro: &sqlx::Error) -> StoreError {
    if erro
        .as_database_error()
        .is_some_and(|db| db.code().as_deref() == Some("23505"))
    {
        return StoreError::VersionConflict;
    }
    map_erro_sql(erro)
}
