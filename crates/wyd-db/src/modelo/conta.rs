//! Identificadores de conta e de personagem.
//!
//! Tipos de valor sem IO, sem regra de negócio.

/// Identificador de conta de jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdConta(pub i64);

/// Identificador de personagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdPersonagem(pub i64);

/// Identificador de pessoa (dono da conta).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdPessoa(pub i64);
