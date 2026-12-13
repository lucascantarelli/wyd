//! Linha aplicada do ledger, sem banco e sem data.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/applied.md`.

use crate::migracao::serie::soma_verificacao::SomaVerificacao;
use crate::migracao::serie::versao::{Slug, Versao};

/// O que o ledger devolve por linha.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigracaoAplicada {
    /// Versão registrada no ledger.
    pub version: Versao,
    /// Slug registrado no ledger.
    pub slug: Slug,
    /// SomaVerificacao registrado no ledger.
    pub checksum: SomaVerificacao,
}
