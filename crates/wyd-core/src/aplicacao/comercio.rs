//! Caso de uso da troca atômica de moeda e item em comércio de NPC (`LCORE-04`).

use super::sessao::{executar, Releitura};
use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::personagem::ItemResumo;
use crate::modelo::sessao::{CharacterTradeSave, CommitReceipt, Operacao, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

const MAX_SLOT: u8 = 79;

/// Grava a troca de moeda e de um slot do personagem selecionado na sessão viva.
///
/// O core valida a forma da troca (saldo não negativo, slot `0..=79`, item
/// resultante/esperado válido e troca de presença) e a sessão viva com o
/// personagem selecionado; o adaptador reforça tudo na transação com CAS de
/// saldo e slot. Uma recusa aqui não chama `commit`.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para troca
/// malformada; e os erros de leitura/commit do adaptador.
pub fn salvar_comercio_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    trade: CharacterTradeSave,
) -> Result<CommitReceipt, StoreError> {
    if !trade_valida(&trade) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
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
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterTrade {
        session_id,
        account_id,
        character_id,
        trade,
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

fn trade_valida(trade: &CharacterTradeSave) -> bool {
    if trade.coin_expected < 0 || trade.coin_after < 0 || trade.slot > MAX_SLOT {
        return false;
    }
    match (&trade.expected_item, &trade.after_item) {
        (None, Some(depois)) => item_valido(depois),
        (Some(antes), None) => item_valido(antes),
        _ => false,
    }
}

pub(crate) fn item_valido(item: &ItemResumo) -> bool {
    if item.index <= 0 || item.qty < 1 || item.refine > 15 || item.gem_effect > 4 {
        return false;
    }
    if (item.gem_effect == 0) != (item.gem_value == 0) {
        return false;
    }
    item.gem_effect == 0 || item.ancient || item.refine >= 10
}
