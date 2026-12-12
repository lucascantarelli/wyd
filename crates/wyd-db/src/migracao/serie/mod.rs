//! Camada pura do runner: versões, checksum, SQL, arquivo, série e plano.

pub mod aplicada;
pub mod arquivo;
pub mod conjunto;
pub mod plano;
pub mod soma_verificacao;
pub mod sql;
pub mod versao;

pub use aplicada::AppliedMigration;
pub use arquivo::{parse, FileError, RawMigration};
pub use conjunto::{MigrationSet, SetError};
pub use plano::{plan, Drift, DriftKind, Plan};
pub use soma_verificacao::{Checksum, ChecksumError};
pub use sql::{Sql, SqlTextError};
pub use versao::{Slug, SlugError, Version, VersionError};
