//! Gravação atômica do avanço da quest e das mudanças de item (`SaveCharacterQuest`).

use super::super::erros::map_erro_sql;
use super::bau::travar_sessao_e_personagem;
use super::comercio::map_item_error;
use crate::adaptador::postgres::personagem;
use sqlx::PgConnection;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::quest::{CharacterQuestSave, ItemQuestSave};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn salvar_quest(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: &CharacterQuestSave,
) -> Result<i64, StoreError> {
    let (sid, _aid, _coin) =
        travar_sessao_e_personagem(conn, session_id, account_id, character_id).await?;
    let cid = i64::try_from(character_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
    let etapa_esperada = i16::from(save.etapa_esperada);
    let atual = personagem::character_quest_lock(conn, cid, &save.quest_code)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if save.etapa_esperada == 0 {
        if atual.is_some() {
            return Err(StoreError::VersionConflict);
        }
    } else {
        let Some(linha) = atual else {
            return Err(StoreError::VersionConflict);
        };
        if linha.step != etapa_esperada || linha.progress != 1 || linha.completed {
            return Err(StoreError::VersionConflict);
        }
    }
    let mut itens: Vec<&ItemQuestSave> = save.itens.iter().collect();
    itens.sort_by_key(|item| item.slot);
    let mut conferidos = Vec::with_capacity(itens.len());
    for item in &itens {
        let slot = i16::from(item.slot);
        let atual_item = personagem::character_item_lock(conn, cid, slot)
            .await
            .map_err(|e| map_erro_sql(&e))?;
        if atual_item != item.esperado {
            return Err(StoreError::VersionConflict);
        }
        conferidos.push((slot, *item, atual_item));
    }
    for (slot, item, atual_item) in conferidos {
        match (&item.resultado, &atual_item) {
            (Some(depois), Some(_)) => {
                let linhas = personagem::atualizar_item_personagem(conn, cid, slot, depois)
                    .await
                    .map_err(|e| map_erro_sql(&e))?;
                if linhas != 1 {
                    return Err(StoreError::VersionConflict);
                }
            }
            (Some(depois), None) => {
                personagem::inserir_item_personagem(conn, cid, slot, depois)
                    .await
                    .map_err(|e| map_item_error(&e))?;
            }
            (None, Some(_)) => {
                let linhas = personagem::character_trade_item_delete(conn, cid, slot)
                    .await
                    .map_err(|e| map_erro_sql(&e))?;
                if linhas != 1 {
                    return Err(StoreError::VersionConflict);
                }
            }
            (None, None) => return Err(StoreError::VersionConflict),
        }
    }
    let etapa_resultante = i16::from(save.etapa_resultante);
    let concluida = save.etapa_resultante == 4;
    if save.etapa_esperada == 0 {
        personagem::character_quest_insert(
            conn,
            cid,
            &save.quest_code,
            etapa_resultante,
            concluida,
        )
        .await
        .map_err(|e| map_item_error(&e))?;
    } else {
        let linhas = personagem::character_quest_update(
            conn,
            cid,
            &save.quest_code,
            etapa_esperada,
            etapa_resultante,
            concluida,
        )
        .await
        .map_err(|e| map_erro_sql(&e))?;
        if linhas != 1 {
            return Err(StoreError::VersionConflict);
        }
    }
    let linhas = personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(sid)
}
