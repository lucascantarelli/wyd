//! Transferência atômica de itens e ouro entre dois jogadores (`G-06`).
//!
//! Trava sessões e personagens em ordem determinística de personagem, confere
//! CAS de moeda e de cada slot dos dois lados antes de qualquer escrita e aplica
//! tudo na mesma transação; qualquer divergência devolve `VersionConflict` e
//! nada muda.

use super::super::erros::map_erro_sql;
use super::super::mapeamento::i64_de_u64;
use super::abrir;
use super::comercio::map_item_error;
use crate::adaptador::postgres::{personagem, sessao};
use sqlx::{PgConnection, PgPool};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::recompensa::CarryItemChange;
use wyd_core::modelo::troca::{LadoDaTroca, TrocaEntrePersonagens};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

struct LadoTravado<'a> {
    lado: &'a LadoDaTroca,
    account_id: i64,
    character_id: i64,
    itens: Vec<(i16, Option<ItemResumo>, Option<ItemResumo>)>,
}

pub(super) async fn aplicar(pool: &PgPool, troca: TrocaEntrePersonagens) -> Result<(), StoreError> {
    let mut tx = abrir(pool).await?;
    let resultado = aplicar_em(&mut tx, &troca).await;
    if let Err(erro) = resultado {
        let _ = tx.rollback().await;
        return Err(erro);
    }
    super::super::erros::confirmar_commit(tx.commit().await)
}

async fn aplicar_em(
    conn: &mut PgConnection,
    troca: &TrocaEntrePersonagens,
) -> Result<(), StoreError> {
    let mut lados: Vec<&LadoDaTroca> = vec![&troca.a, &troca.b];
    lados.sort_by_key(|lado| lado.personagem.get());
    if lados[0].personagem == lados[1].personagem || lados[0].sessao == lados[1].sessao {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    let mut travados = Vec::with_capacity(2);
    for lado in lados {
        travados.push(travar_lado(conn, lado).await?);
    }
    for travado in &travados {
        for (slot, esperado, _) in &travado.itens {
            let atual = personagem::character_item_lock(conn, travado.character_id, *slot)
                .await
                .map_err(|e| map_erro_sql(&e))?;
            if atual != *esperado {
                return Err(StoreError::VersionConflict);
            }
        }
    }
    for travado in &travados {
        for (slot, esperado, depois) in &travado.itens {
            match (esperado, depois) {
                (_, Some(item)) => {
                    if esperado.is_some() {
                        let linhas = personagem::atualizar_item_personagem(
                            conn,
                            travado.character_id,
                            *slot,
                            item,
                        )
                        .await
                        .map_err(|e| map_erro_sql(&e))?;
                        if linhas != 1 {
                            return Err(StoreError::VersionConflict);
                        }
                    } else {
                        personagem::inserir_item_personagem(
                            conn,
                            travado.character_id,
                            *slot,
                            item,
                        )
                        .await
                        .map_err(|e| map_item_error(&e))?;
                    }
                }
                (Some(_), None) => {
                    let linhas =
                        personagem::character_trade_item_delete(conn, travado.character_id, *slot)
                            .await
                            .map_err(|e| map_erro_sql(&e))?;
                    if linhas != 1 {
                        return Err(StoreError::VersionConflict);
                    }
                }
                (None, None) => {}
            }
        }
        let linhas = personagem::character_trade_coin_update(
            conn,
            travado.character_id,
            travado.account_id,
            travado.lado.moeda_depois,
        )
        .await
        .map_err(|e| map_erro_sql(&e))?;
        if linhas != 1 {
            return Err(StoreError::VersionConflict);
        }
        let _ = travado;
    }
    Ok(())
}

async fn travar_lado<'a>(
    conn: &mut PgConnection,
    lado: &'a LadoDaTroca,
) -> Result<LadoTravado<'a>, StoreError> {
    let sid = i64_de_u64(lado.sessao.get()).ok_or(StoreError::NotFound)?;
    let sessao_linha = sessao::session_lock(conn, sid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    let Some(sessao_linha) = sessao_linha else {
        return Err(StoreError::NotFound);
    };
    let aid = i64_de_u64(lado.conta.get()).ok_or(StoreError::InvariantViolation(
        InvariantViolation::SessionAccountMismatch,
    ))?;
    if sessao_linha.account_id != aid {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if sessao_linha.released {
        return Err(StoreError::VersionConflict);
    }
    let cid = i64_de_u64(lado.personagem.get()).ok_or(StoreError::VersionConflict)?;
    if sessao_linha.character_id != Some(cid) {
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
    if linha.coin != lado.moeda_esperada {
        return Err(StoreError::VersionConflict);
    }
    let mut vistos = std::collections::BTreeSet::new();
    let mut itens = Vec::with_capacity(lado.itens.len());
    for mudanca in &lado.itens {
        let CarryItemChange {
            slot,
            expected_item,
            after_item,
        } = mudanca;
        if *slot >= 64 || !vistos.insert(*slot) {
            return Err(StoreError::InvariantViolation(InvariantViolation::Other));
        }
        itens.push((16 + i16::from(*slot), *expected_item, *after_item));
    }
    Ok(LadoTravado {
        lado,
        account_id: aid,
        character_id: cid,
        itens,
    })
}
