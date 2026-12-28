//! Casos de uso da vida do personagem (`SaveCharacterHp`/`SaveCharacterMp`).
//!
//! O core valida sessão viva, personagem selecionado e valor não negativo
//! antes de chamar o `commit`; o adaptador reforça as invariantes na transação.

use crate::modelo::id::{CharacterId, SessionId};
use crate::modelo::sessao::{CommitReceipt, Operacao, SessionSnapshot, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

use super::sessao::{executar, Releitura};

fn sessao_do_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    character_id: CharacterId,
) -> Result<SessionSnapshot, StoreError> {
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if !sessao.esta_viva() || sessao.character_id != Some(character_id) {
        return Err(StoreError::VersionConflict);
    }
    Ok(sessao)
}

fn validar_valor(valor: i32) -> Result<(), StoreError> {
    if valor < 0 {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    Ok(())
}

/// Grava o HP atual do personagem selecionado na sessão viva.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para HP negativo; e
/// os erros de leitura/commit do adaptador.
pub fn salvar_hp_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    character_id: CharacterId,
    hp: i32,
) -> Result<CommitReceipt, StoreError> {
    let sessao = sessao_do_personagem(repositorio, session_id, character_id)?;
    validar_valor(hp)?;
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterHp {
        session_id,
        account_id: sessao.account_id,
        character_id,
        hp,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id: sessao.account_id,
        },
    )
}

/// Grava o MP atual do personagem selecionado na sessão viva.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para MP negativo; e
/// os erros de leitura/commit do adaptador.
pub fn salvar_mp_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    character_id: CharacterId,
    mp: i32,
) -> Result<CommitReceipt, StoreError> {
    let sessao = sessao_do_personagem(repositorio, session_id, character_id)?;
    validar_valor(mp)?;
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterMp {
        session_id,
        account_id: sessao.account_id,
        character_id,
        mp,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id: sessao.account_id,
        },
    )
}
