//! Gravação de posição e última cidade do personagem selecionado na sessão viva.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::cidade_valida;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn salvar_posicao(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    posicao: Ponto,
    last_city: Option<i16>,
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
    let (Some(x), Some(y)) = (i16::try_from(posicao.x).ok(), i16::try_from(posicao.y).ok()) else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::InvalidPosition,
        ));
    };
    if x < 0 || y < 0 {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::InvalidPosition,
        ));
    }
    if last_city.is_some_and(|id| !cidade_valida(id)) {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::InvalidLastCity,
        ));
    }
    let atualizado = personagem::character_position_update(conn, cid, aid, x, y, last_city)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if atualizado.is_some() {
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
        Some(_) => Err(StoreError::VersionConflict),
    }
}
