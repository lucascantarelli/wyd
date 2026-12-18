//! Aplicação de cada operação da UoW dentro da transação aberta.

use super::super::erros::map_erro_sql;
use super::super::handoff;
use super::super::mapeamento::{i64_de_u64, motivo_de_texto, texto_de_motivo};
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{Operacao, ReleaseReason};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Aplica uma operação e devolve o identificador da sessão afetada.
pub(super) async fn aplicar(
    conn: &mut PgConnection,
    operacao: &Operacao,
) -> Result<i64, StoreError> {
    match operacao {
        Operacao::OpenSession {
            account_id,
            group_id,
            channel,
            client_version,
        } => abrir(conn, *account_id, *group_id, *channel, *client_version).await,
        Operacao::OpenSessionWithHandoff {
            account_id,
            group_id,
            channel,
            client_version,
            digest,
            expires_at,
        } => {
            abrir_com_troca(
                conn,
                *account_id,
                *group_id,
                *channel,
                *client_version,
                *digest,
                *expires_at,
            )
            .await
        }
        Operacao::SelectCharacter {
            session_id,
            account_id,
            character_id,
        } => selecionar(conn, *session_id, *account_id, *character_id).await,
        Operacao::ReleaseSession { session_id, reason } => {
            liberar(conn, *session_id, *reason).await
        }
        Operacao::SaveCharacterPosition {
            session_id,
            account_id,
            character_id,
            posicao,
        } => salvar_posicao(conn, *session_id, *account_id, *character_id, *posicao).await,
    }
}

async fn abrir(
    conn: &mut PgConnection,
    account_id: AccountId,
    group_id: i16,
    channel: i16,
    client_version: i32,
) -> Result<i64, StoreError> {
    let aid = i64_de_u64(account_id.get())
        .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    admitir_canal(conn, group_id, channel).await?;
    sessao::session_open(conn, aid, group_id, channel, client_version)
        .await
        .map_err(|e| map_erro_sql(&e))
}

async fn abrir_com_troca(
    conn: &mut PgConnection,
    account_id: AccountId,
    group_id: i16,
    channel: i16,
    client_version: i32,
    digest: [u8; 32],
    expires_at: i64,
) -> Result<i64, StoreError> {
    if !handoff::consumir(conn, digest, group_id, channel, expires_at).await? {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::HandoffAlreadyConsumed,
        ));
    }
    abrir(conn, account_id, group_id, channel, client_version).await
}

async fn admitir_canal(
    conn: &mut PgConnection,
    group_id: i16,
    channel: i16,
) -> Result<(), StoreError> {
    let Some(canal) = sessao::channel_lock(conn, group_id, channel)
        .await
        .map_err(|e| map_erro_sql(&e))?
    else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::ChannelNotFound,
        ));
    };
    let max_players = canal
        .max_players
        .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    let maintenance = canal
        .maintenance
        .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    let role = canal
        .role
        .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    if !matches!(role.as_str(), "normal" | "verde") || max_players < 0 {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    if !canal.enabled {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::ChannelDisabled,
        ));
    }
    if maintenance {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::ChannelMaintenance,
        ));
    }
    let vivas = sessao::channel_live_sessions(conn, group_id, channel)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if vivas >= i64::from(max_players) {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::ChannelFull,
        ));
    }
    Ok(())
}

async fn selecionar(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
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
    if sessao.released || sessao.character_id.is_some() {
        return Err(StoreError::VersionConflict);
    }
    let Some(cid) = i64_de_u64(character_id.get()) else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        ));
    };
    let personagem = personagem::character_selection_state(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let Some(personagem) = personagem else {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        ));
    };
    if personagem.account_id != aid {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterOtherAccount,
        ));
    }
    if personagem.deleted {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterDeleted,
        ));
    }
    let atualizada = sessao::session_select_character(conn, sid, aid, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    match atualizada {
        Some(id) => Ok(id),
        None => Err(StoreError::VersionConflict),
    }
}

async fn liberar(
    conn: &mut PgConnection,
    session_id: SessionId,
    reason: ReleaseReason,
) -> Result<i64, StoreError> {
    let sid = i64_de_u64(session_id.get()).ok_or(StoreError::NotFound)?;
    let sessao = sessao::session_lock(conn, sid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let Some(sessao) = sessao else {
        return Err(StoreError::NotFound);
    };
    if sessao.released {
        let Some(motivo_atual) = sessao.released_reason.as_deref().and_then(motivo_de_texto) else {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::InvalidReleaseReason,
            ));
        };
        if motivo_atual == reason {
            return Ok(sid);
        }
        return Err(StoreError::VersionConflict);
    }
    if sessao.released_reason.is_some() {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    let liberada = sessao::session_release(conn, sid, texto_de_motivo(reason))
        .await
        .map_err(|e| map_erro_sql(&e))?;
    match liberada {
        Some(id) => Ok(id),
        None => Err(StoreError::VersionConflict),
    }
}

async fn salvar_posicao(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    posicao: Ponto,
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
    let atualizado = personagem::character_position_update(conn, cid, aid, x, y)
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
