//! Porta `CoreRepository` do contrato C4 (`LCORE-04`).
//!
//! O core define a forma dos snapshots, da unidade de trabalho e dos erros
//! tipados; o adaptador do `wyd-db` é dono da transação, do SQL e do mapeamento
//! de constraint. Nenhuma linha, driver ou conexão atravessa esta porta.

use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::sessao::{CharacterSnapshot, CommitReceipt, SessionSnapshot, UnitOfWork};

/// Motivo tipado de uma violação de invariante devolvida pelo adaptador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvariantViolation {
    /// Conta ou personagem já possui sessão viva.
    AlreadyLive,
    /// A sessão pertence a outra conta que não a solicitante.
    SessionAccountMismatch,
    /// O personagem pertence a outra conta.
    CharacterOtherAccount,
    /// O personagem informado não está disponível para a conta.
    CharacterNotAvailable,
    /// O personagem está excluído.
    CharacterDeleted,
    /// Já existe personagem vivo com o mesmo nome normalizado.
    CharacterNameTaken,
    /// A conta já tem personagem vivo na mesma vaga.
    CharacterSlotTaken,
    /// O canal informado não existe.
    ChannelNotFound,
    /// O canal existe, mas está desabilitado (`enabled = false`).
    ChannelDisabled,
    /// O canal existe, mas está em manutenção.
    ChannelMaintenance,
    /// O canal atingiu `max_players` sessões vivas.
    ChannelFull,
    /// O motivo de liberação não é aceito.
    InvalidReleaseReason,
    /// A posição não cabe no domínio persistido do personagem.
    InvalidPosition,
    /// A última cidade não está em `0..=4`.
    InvalidLastCity,
    /// O digest do handoff de troca de canal já foi consumido.
    HandoffAlreadyConsumed,
    /// Outra constraint ou invariante sem motivo específico.
    Other,
}

/// Falha tipada da porta de persistência de sessão/personagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// A linha apontada pela operação não existe mais.
    NotFound,
    /// A pré-condição de estado da operação não vale mais.
    VersionConflict,
    /// Constraint ou invariante violada; nada é gravado.
    InvariantViolation(InvariantViolation),
    /// Conexão, timeout ou conflito antes do commit; pode ser reconstruída após nova leitura.
    Unavailable {
        /// `true` quando repetir a operação após nova leitura pode funcionar.
        retryable: bool,
    },
    /// O commit pode ter sido aplicado, mas a resposta não chegou.
    ///
    /// Exige nova leitura de `load_session`/`load_character`; a unidade de
    /// trabalho nunca é reenviada às cegas.
    CommitUncertain,
}

/// Porta de persistência de sessão e personagem do contrato C4.
pub trait CoreRepository {
    /// Lê uma sessão pelo identificador; ausência é `Ok(None)`, nunca erro.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura não puder ser feita.
    fn load_session(&self, session_id: SessionId) -> Result<Option<SessionSnapshot>, StoreError>;

    /// Lê um personagem escopado à conta; outra conta ou excluído é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura não puder ser feita.
    fn load_character(
        &self,
        character_id: CharacterId,
        account_id: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError>;

    /// Aplica a unidade de trabalho na ordem recebida e devolve o recibo final.
    ///
    /// O adaptador abre a transação, aplica todas as operações ou desfaz todas
    /// e devolve o estado final observado. Uma falha depois do commit sem
    /// resposta vira [`StoreError::CommitUncertain`].
    ///
    /// # Errors
    ///
    /// Devolve um dos erros tipados de [`StoreError`].
    fn commit(&mut self, unidade: UnitOfWork) -> Result<CommitReceipt, StoreError>;
}
