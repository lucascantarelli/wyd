//! Gravação atômica do baú da conta: moeda (`SaveCargoCoin`) e item (`SaveCargoItem`).
//! Os dois caminhos serializam pela conta, incrementam `game.character.version` depois
//! das escritas e desfazem a transação em conflito ou falha.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use super::comercio::map_item_error;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::PgConnection;
use wyd_core::modelo::bau::{CargoCoinSave, CargoItemMove, LocalDeItem, LugarDeItem};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

pub(super) async fn travar_sessao_e_personagem(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
) -> Result<(i64, i64, i64), StoreError> {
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
    if !personagem::account_lock(conn, aid)
        .await
        .map_err(|e| map_erro_sql(&e))?
    {
        return Err(StoreError::NotFound);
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
    Ok((sid, aid, linha.coin))
}

pub(super) async fn salvar_moeda(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: &CargoCoinSave,
) -> Result<i64, StoreError> {
    let (sid, aid, coin) =
        travar_sessao_e_personagem(conn, session_id, account_id, character_id).await?;
    if coin != save.coin_expected {
        return Err(StoreError::VersionConflict);
    }
    let carteira = personagem::vault_coin_lock(conn, aid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if carteira.unwrap_or(0) != save.vault_coin_expected {
        return Err(StoreError::VersionConflict);
    }
    let alteradas =
        personagem::character_trade_coin_update(conn, cid(character_id), aid, save.coin_after)
            .await
            .map_err(|e| map_erro_sql(&e))?;
    if alteradas != 1 {
        return Err(StoreError::VersionConflict);
    }
    match carteira {
        Some(_) => {
            let linhas = personagem::vault_coin_update(conn, aid, save.vault_coin_after)
                .await
                .map_err(|e| map_erro_sql(&e))?;
            if linhas != 1 {
                return Err(StoreError::VersionConflict);
            }
        }
        None => {
            personagem::vault_coin_insert(conn, aid, save.vault_coin_after)
                .await
                .map_err(|e| map_item_error(&e))?;
        }
    }
    Ok(sid)
}

fn cid(character_id: CharacterId) -> i64 {
    i64::try_from(character_id.get()).unwrap_or(i64::MAX)
}

pub(super) async fn salvar_item(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    mov: &CargoItemMove,
) -> Result<i64, StoreError> {
    let (sid, aid, _coin) =
        travar_sessao_e_personagem(conn, session_id, account_id, character_id).await?;
    let cid = cid(character_id);
    let (origem, destino) = ordenar_locais(mov.origem, mov.destino);
    let atual_origem = travar_local(conn, cid, aid, origem)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let atual_destino = travar_local(conn, cid, aid, destino)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let (esperado_1, esperado_2, resultado_1, resultado_2) = if origem == mov.origem {
        (
            &mov.origem_esperada,
            &mov.destino_esperado,
            &mov.origem_resultante,
            &mov.destino_resultante,
        )
    } else {
        (
            &mov.destino_esperado,
            &mov.origem_esperada,
            &mov.destino_resultante,
            &mov.origem_resultante,
        )
    };
    if !confere(esperado_1, &atual_origem) || !confere(esperado_2, &atual_destino) {
        return Err(StoreError::VersionConflict);
    }
    remover_local(conn, cid, aid, origem, atual_origem).await?;
    remover_local(conn, cid, aid, destino, atual_destino).await?;
    gravar_local(conn, cid, aid, origem, resultado_1).await?;
    gravar_local(conn, cid, aid, destino, resultado_2).await?;
    let linhas = personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(sid)
}

fn confere(esperado: &Option<ItemResumo>, atual: &Option<ItemResumo>) -> bool {
    esperado == atual
}

fn chave(local: LocalDeItem) -> (u8, u8) {
    (local.lugar as u8, local.slot)
}

fn ordenar_locais(a: LocalDeItem, b: LocalDeItem) -> (LocalDeItem, LocalDeItem) {
    if chave(a) <= chave(b) {
        (a, b)
    } else {
        (b, a)
    }
}

async fn travar_local(
    conn: &mut PgConnection,
    cid: i64,
    aid: i64,
    local: LocalDeItem,
) -> Result<Option<ItemResumo>, sqlx::Error> {
    match local.lugar {
        LugarDeItem::Equip => {
            personagem::character_item_lock(conn, cid, i16::from(local.slot)).await
        }
        LugarDeItem::Carry => {
            personagem::character_item_lock(conn, cid, 16 + i16::from(local.slot)).await
        }
        LugarDeItem::Cargo => personagem::vault_item_lock(conn, aid, i16::from(local.slot)).await,
    }
}

async fn remover_local(
    conn: &mut PgConnection,
    cid: i64,
    aid: i64,
    local: LocalDeItem,
    atual: Option<ItemResumo>,
) -> Result<(), StoreError> {
    if atual.is_none() {
        return Ok(());
    }
    let linhas = match local.lugar {
        LugarDeItem::Equip => {
            personagem::character_trade_item_delete(conn, cid, i16::from(local.slot))
                .await
                .map_err(|e| map_erro_sql(&e))?
        }
        LugarDeItem::Carry => {
            personagem::character_trade_item_delete(conn, cid, 16 + i16::from(local.slot))
                .await
                .map_err(|e| map_erro_sql(&e))?
        }
        LugarDeItem::Cargo => personagem::vault_item_delete(conn, aid, i16::from(local.slot))
            .await
            .map_err(|e| map_erro_sql(&e))?,
    };
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(())
}

async fn gravar_local(
    conn: &mut PgConnection,
    cid: i64,
    aid: i64,
    local: LocalDeItem,
    item: &Option<ItemResumo>,
) -> Result<(), StoreError> {
    let Some(item) = item else {
        return Ok(());
    };
    let resultado = match local.lugar {
        LugarDeItem::Equip => {
            personagem::inserir_item_personagem(conn, cid, i16::from(local.slot), item).await
        }
        LugarDeItem::Carry => {
            personagem::inserir_item_personagem(conn, cid, 16 + i16::from(local.slot), item).await
        }
        LugarDeItem::Cargo => {
            personagem::inserir_item_bau(conn, aid, i16::from(local.slot), item).await
        }
    };
    resultado.map_err(|e| map_item_error(&e))
}
