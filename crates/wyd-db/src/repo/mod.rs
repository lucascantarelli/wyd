//! Operações de repositório: leitura C4, save, fila de entrega, grants e economia.
//!
//! O SQL de todo o módulo mora em [`pg`]; cada submódulo é dono do contrato da operação e da
//! tradução de erro. A página de cada unidade está em `planejamento-0.1.0/wyd-db/src/repo/`.
//! `sqlx` entra aqui porque o repositório é a borda de banco; a regra de dependência do crate
//! continua valendo para `migrate` e `provision`.

pub mod characters;
pub mod delivery;
pub mod grants;
pub(crate) mod pg;
pub mod sessions;

use thiserror::Error;

/// Falha de leitura ou de operação de repositório, já sem DSN nem PII.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RepoError {
    /// O driver, a conexão ou o commit não confirmaram a operação.
    #[error("banco indisponível: {detail}")]
    Unavailable {
        /// Diagnóstico do driver, com DSN redigida.
        detail: String,
    },
}

impl RepoError {
    /// Monta a falha a partir do erro do driver, redigindo qualquer DSN no texto.
    #[must_use]
    pub(crate) fn driver(error: sqlx::Error) -> Self {
        Self::Unavailable {
            detail: crate::migrate::error::redigir_dsn(&error.to_string()),
        }
    }
}
