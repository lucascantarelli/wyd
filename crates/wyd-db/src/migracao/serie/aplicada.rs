//! Linha aplicada do ledger, sem banco e sem data.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/applied.md`.

use crate::migracao::serie::soma_verificacao::Checksum;
use crate::migracao::serie::versao::{Slug, Version};

/// O que o ledger devolve por linha.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedMigration {
    /// Versão registrada no ledger.
    pub version: Version,
    /// Slug registrado no ledger.
    pub slug: Slug,
    /// Checksum registrado no ledger.
    pub checksum: Checksum,
}
