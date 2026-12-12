//! Erro de topo do crate, para o tipo que atravessa camadas.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/erro.md`.

use thiserror::Error;

/// Falha de repositório, já sem DSN nem PII.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErroRepositorio {
    /// O driver, a conexão ou o commit não confirmaram a operação.
    #[error("banco indisponível: {detail}")]
    Indisponivel {
        /// Diagnóstico do driver, com DSN redigida.
        detail: String,
    },
}

impl ErroRepositorio {
    /// Monta a falha a partir do erro do driver, redigindo qualquer DSN no texto.
    #[must_use]
    pub(crate) fn driver(error: sqlx::Error) -> Self {
        Self::Indisponivel {
            detail: crate::migracao::erro::redigir_dsn(&error.to_string()),
        }
    }
}
