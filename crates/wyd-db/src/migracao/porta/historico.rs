//! Porta somente leitura do ledger.

use crate::migracao::serie::aplicada::MigracaoAplicada;
use thiserror::Error;

/// Consulta o que já foi aplicado.
pub trait Historico: Send + Sync {
    /// Devolve as linhas aplicadas; tabela ausente é `Ok(vec![])`.
    async fn applied(&self) -> Result<Vec<MigracaoAplicada>, ErroHistorico>;
}

/// Falha de leitura ou de forma do ledger.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErroHistorico {
    /// A tabela do ledger existe com colunas ou tipos divergentes.
    #[error("ledger com forma divergente: {detail}")]
    Shape {
        /// Detalhe da divergência encontrada.
        detail: String,
    },
    /// A consulta ao ledger falhou.
    #[error("falha ao consultar o ledger: {detail}")]
    Query {
        /// Detalhe do erro do driver.
        detail: String,
    },
}
