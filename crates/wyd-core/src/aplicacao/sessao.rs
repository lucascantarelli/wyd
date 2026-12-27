//! Casos de uso de sessão e personagem sobre `CoreRepository` (`LCORE-04`).
//!
//! O core escolhe a operação, valida o que já pode decidir pelo estado lido e
//! só então chama `commit`. O adaptador continua responsável pela atomicidade
//! e pelas invariantes que dependem do banco. Depois de `CommitUncertain`, o
//! core não reenvia a unidade de trabalho: relê a sessão alvo e, quando a
//! operação envolve personagem, também o personagem, e propaga a incerteza.

use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::personagem::cidade_valida;
use crate::modelo::posicao::Ponto;
use crate::modelo::sessao::{CommitReceipt, Operacao, ReleaseReason, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

/// Abre uma sessão viva com personagem nulo.
///
/// # Errors
///
/// Propaga o erro tipado do adaptador: sessão viva duplicada, canal inexistente,
/// versão inválida, indisponibilidade ou incerteza de commit.
pub fn abrir_sessao<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    account_id: AccountId,
    group_id: i16,
    channel: i16,
    client_version: i32,
) -> Result<CommitReceipt, StoreError> {
    let unidade = UnitOfWork::nova(Operacao::OpenSession {
        account_id,
        group_id,
        channel,
        client_version,
    });
    executar(repositorio, unidade, Releitura::Nenhuma)
}

/// Abre uma sessão viva consumindo o handoff de troca de canal na mesma transação.
///
/// A UoW contém uma única operação `OpenSessionWithHandoff`; o adaptador consome
/// o digest e abre a sessão atomicamente. Consumo duplicado devolve
/// `InvariantViolation::HandoffAlreadyConsumed` sem chamar `commit` de novo, e
/// `CommitUncertain` não reenvia a operação.
///
/// # Errors
///
/// Propaga o erro tipado do adaptador: handoff já consumido, sessão viva
/// duplicada, canal inexistente/desabilitado/manutenção/lotado, indisponibilidade
/// ou incerteza de commit.
pub fn abrir_sessao_com_troca<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    account_id: AccountId,
    group_id: i16,
    channel: i16,
    client_version: i32,
    digest: [u8; 32],
    expires_at: i64,
) -> Result<CommitReceipt, StoreError> {
    let unidade = UnitOfWork::nova(Operacao::OpenSessionWithHandoff {
        account_id,
        group_id,
        channel,
        client_version,
        digest,
        expires_at,
    });
    executar(repositorio, unidade, Releitura::Nenhuma)
}

/// Seleciona um personagem em uma sessão viva ainda sem personagem.
///
/// A leitura da sessão e do personagem decide o que já é possível recusar no
/// core; uma recusa aqui não chama `commit`. O adaptador reforça as mesmas
/// condições dentro da transação.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// já tem personagem; `InvariantViolation` para conta divergente, personagem de
/// outra conta, excluído ou ausente; e os erros de leitura/commit do adaptador.
pub fn selecionar_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
) -> Result<CommitReceipt, StoreError> {
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if sessao.account_id != account_id {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if !sessao.esta_viva() || sessao.character_id.is_some() {
        return Err(StoreError::VersionConflict);
    }
    let personagem = repositorio
        .load_character(character_id, account_id)?
        .ok_or(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        ))?;
    if personagem.account_id != account_id {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterOtherAccount,
        ));
    }
    if personagem.deleted_at_ms.is_some() {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::CharacterDeleted,
        ));
    }
    let unidade = UnitOfWork::nova(Operacao::SelectCharacter {
        session_id,
        account_id,
        character_id,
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

/// Grava a posição eventual do personagem selecionado na sessão viva.
///
/// A posição só é enviada ao adaptador quando a sessão está viva, já selecionou
/// exatamente o personagem informado e a posição cabe no domínio persistido
/// (`SMALLINT` não negativo); uma recusa aqui não chama `commit`.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::InvalidPosition` para
/// coordenada negativa ou acima de `SMALLINT`; e os erros de leitura/commit do
/// adaptador.
pub fn salvar_posicao_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    character_id: CharacterId,
    posicao: Ponto,
) -> Result<CommitReceipt, StoreError> {
    salvar_posicao_e_cidade(repositorio, session_id, character_id, posicao, None)
}

/// Grava a posição eventual e a última cidade observada da sessão viva.
///
/// `last_city` é `Some(0..=4)` aceito pela coluna (o servidor grava `Some(0..=3)`; Noatum `4`
/// não é ponto de nascimento); `None` preserva a coluna atual. A posição e a cidade seguem as
/// mesmas pré-condições de sessão viva e personagem selecionado da gravação de posição.
///
/// # Errors
///
/// `InvariantViolation::InvalidLastCity` para cidade fora de `0..=4`, além dos erros de
/// `salvar_posicao_personagem`.
pub fn salvar_posicao_e_cidade<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    character_id: CharacterId,
    posicao: Ponto,
    last_city: Option<i16>,
) -> Result<CommitReceipt, StoreError> {
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if !sessao.esta_viva() || sessao.character_id != Some(character_id) {
        return Err(StoreError::VersionConflict);
    }
    if !posicao_valida(posicao) {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::InvalidPosition,
        ));
    }
    if last_city.is_some_and(|id| !cidade_valida(id)) {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::InvalidLastCity,
        ));
    }
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterPosition {
        session_id,
        account_id: sessao.account_id,
        character_id,
        posicao,
        last_city,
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

/// Libera uma sessão uma vez com o motivo informado.
///
/// Repetir a mesma liberação é idempotente e devolve o recibo observado sem
/// chamar `commit`; um motivo diferente para sessão já liberada é conflito de
/// versão.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão já liberada com
/// outro motivo; e os erros de leitura/commit do adaptador.
pub fn liberar_sessao<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    reason: ReleaseReason,
) -> Result<CommitReceipt, StoreError> {
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if !sessao.esta_viva() {
        if sessao.released_reason == Some(reason) {
            return Ok(sessao.into());
        }
        return Err(StoreError::VersionConflict);
    }
    let unidade = UnitOfWork::nova(Operacao::ReleaseSession { session_id, reason });
    executar(repositorio, unidade, Releitura::Sessao(session_id))
}

pub(super) enum Releitura {
    Nenhuma,
    Sessao(SessionId),
    SessaoEPersonagem {
        session_id: SessionId,
        character_id: CharacterId,
        account_id: AccountId,
    },
}

pub(super) fn executar<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    unidade: UnitOfWork,
    releitura: Releitura,
) -> Result<CommitReceipt, StoreError> {
    match repositorio.commit(unidade) {
        Ok(recibo) => Ok(recibo),
        Err(StoreError::CommitUncertain) => {
            match releitura {
                Releitura::Nenhuma => {}
                Releitura::Sessao(session_id) => {
                    let _ = repositorio.load_session(session_id);
                }
                Releitura::SessaoEPersonagem {
                    session_id,
                    character_id,
                    account_id,
                } => {
                    let _ = repositorio.load_session(session_id);
                    let _ = repositorio.load_character(character_id, account_id);
                }
            }
            Err(StoreError::CommitUncertain)
        }
        Err(erro) => Err(erro),
    }
}

fn posicao_valida(posicao: Ponto) -> bool {
    let max = i32::from(i16::MAX);
    (0..=max).contains(&posicao.x) && (0..=max).contains(&posicao.y)
}
