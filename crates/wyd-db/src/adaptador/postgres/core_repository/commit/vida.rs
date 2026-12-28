//! Gravação de HP/MP do personagem selecionado na sessão viva.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn salvar_hp(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    hp: i32,
) -> Result<i64, StoreError> {
    salvar_status(
        conn,
        session_id,
        account_id,
        character_id,
        hp,
        personagem::StatusVital::Hp,
    )
    .await
}

pub(super) async fn salvar_mp(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    mp: i32,
) -> Result<i64, StoreError> {
    salvar_status(
        conn,
        session_id,
        account_id,
        character_id,
        mp,
        personagem::StatusVital::Mp,
    )
    .await
}

async fn salvar_status(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    valor: i32,
    vital: personagem::StatusVital,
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
    if valor < 0 {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    let atualizadas = personagem::character_status_vital_update(conn, cid, aid, valor, vital)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if atualizadas == 1 {
        personagem::character_touch_version(conn, cid)
            .await
            .map_err(|e| map_erro_sql(&e))?;
        return Ok(sid);
    }
    let estado = personagem::character_selection_state(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    match estado {
        None => Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        )),
        Some(linha) if linha.account_id != aid => Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterOtherAccount,
        )),
        Some(linha) if linha.deleted => Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterDeleted,
        )),
        Some(_) => Err(StoreError::InvariantViolation(InvariantViolation::Other)),
    }
}
