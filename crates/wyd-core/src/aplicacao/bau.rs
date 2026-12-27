//! Casos de uso do baú da conta (`LCORE-04`): moeda e troca de itens com CAS.

use super::comercio::item_valido;
use super::sessao::{executar, Releitura};
use crate::modelo::bau::{CargoCoinSave, CargoItemMove, LocalDeItem, LugarDeItem};
use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::personagem::ItemResumo;
use crate::modelo::sessao::{CommitReceipt, Operacao, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

const LIMITE_DE_MOEDA: i64 = 2_000_000_000;
const MAX_EQUIP: u8 = 15;
const MAX_CARRY: u8 = 59;
const MAX_CARGO: u8 = 127;

/// Grava a troca de moeda entre personagem e baú no personagem selecionado.
///
/// Valida os quatro saldos em `0..=2_000_000_000`, a sessão viva e o
/// personagem selecionado; o adaptador reforça o CAS e incrementa
/// `game.character.version` na transação. Uma recusa aqui não chama `commit`.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para saldo fora do
/// limite; e os erros de leitura/commit do adaptador.
pub fn salvar_moeda_do_bau<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: CargoCoinSave,
) -> Result<CommitReceipt, StoreError> {
    if !moeda_valida(&save) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    validar_sessao(repositorio, session_id, account_id, character_id)?;
    let unidade = UnitOfWork::nova(Operacao::SaveCargoCoin {
        session_id,
        account_id,
        character_id,
        save,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id,
        },
    )
}

/// Grava a troca de um item entre dois slots (inclusive o baú da conta).
///
/// Valida lugares/slots (`Equip` 0..=15, `Carry` 0..=59, `Cargo` 0..=127), os
/// itens esperados/resultantes e a sessão viva com personagem selecionado; o
/// adaptador reforça o CAS dos dois lados (incluindo `ItemResumo.flags`, fora
/// do fio) e incrementa `game.character.version` na transação. Uma recusa aqui
/// não chama `commit`.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para movimento
/// malformado; e os erros de leitura/commit do adaptador.
pub fn salvar_item_do_bau<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    mov: CargoItemMove,
) -> Result<CommitReceipt, StoreError> {
    if !movimento_valido(&mov) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    validar_sessao(repositorio, session_id, account_id, character_id)?;
    let unidade = UnitOfWork::nova(Operacao::SaveCargoItem {
        session_id,
        account_id,
        character_id,
        mov,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id,
        },
    )
}

fn validar_sessao<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
) -> Result<(), StoreError> {
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if sessao.account_id != account_id {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if !sessao.esta_viva() || sessao.character_id != Some(character_id) {
        return Err(StoreError::VersionConflict);
    }
    Ok(())
}

fn moeda_valida(save: &CargoCoinSave) -> bool {
    let dentro = |valor: i64| (0..=LIMITE_DE_MOEDA).contains(&valor);
    dentro(save.coin_expected)
        && dentro(save.coin_after)
        && dentro(save.vault_coin_expected)
        && dentro(save.vault_coin_after)
}

fn local_valido(local: LocalDeItem) -> bool {
    match local.lugar {
        LugarDeItem::Equip => local.slot <= MAX_EQUIP,
        LugarDeItem::Carry => local.slot <= MAX_CARRY,
        LugarDeItem::Cargo => local.slot <= MAX_CARGO,
    }
}

fn item_opcional_valido(item: Option<&ItemResumo>) -> bool {
    item.is_none_or(item_valido)
}

fn movimento_valido(mov: &CargoItemMove) -> bool {
    if !local_valido(mov.origem) || !local_valido(mov.destino) || mov.origem == mov.destino {
        return false;
    }
    item_opcional_valido(mov.origem_esperada.as_ref())
        && item_opcional_valido(mov.origem_resultante.as_ref())
        && item_opcional_valido(mov.destino_esperado.as_ref())
        && item_opcional_valido(mov.destino_resultante.as_ref())
        && (mov.origem_esperada.is_some() || mov.origem_resultante.is_some())
        && (mov.destino_esperado.is_some() || mov.destino_resultante.is_some())
}
