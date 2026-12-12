//! Erro único do runner e mapa de códigos de saída.

use crate::migracao::porta::fonte::SourceError;
use crate::migracao::porta::historico::LedgerError;
use crate::migracao::porta::unidade_de_trabalho::SqlError;
use crate::migracao::serie::conjunto::SetError;
use crate::migracao::serie::plano::{Drift, DriftKind};
use crate::migracao::serie::versao::{Slug, Version};
use std::fmt;
use std::time::Duration;
/// Resultado do runner.
pub type Result<T> = std::result::Result<T, MigrateError>;

/// Falha do runner.
#[non_exhaustive]
#[derive(Debug)]
pub enum MigrateError {
    /// Configuração inválida antes de tocar o banco.
    Config(ConfigError),
    /// Falha ao abrir a conexão com o PostgreSQL.
    Connect(ConnectError),
    /// Falha ao ler a série do disco.
    Source(SourceError),
    /// O papel conectado não é o esperado pela operação.
    WrongRole {
        /// Papel encontrado na sessão.
        found: String,
        /// Papel exigido pela operação.
        expected: &'static str,
    },
    /// O servidor não é o PostgreSQL esperado.
    WrongServer {
        /// Versão encontrada no servidor.
        found: String,
        /// Versão mínima exigida.
        expected: u8,
    },
    /// A série de migrations não passou na validação.
    SetInvalid(SetError),
    /// Outro processo mantém o advisory lock da série.
    LockBusy {
        /// Tempo esperado antes de desistir.
        waited: Duration,
    },
    /// O disco e o ledger divergem.
    Drift(Vec<Drift>),
    /// Falha de leitura ou de forma do ledger.
    Ledger(LedgerError),
    /// Falha ao executar o SQL de uma versão.
    Sql {
        /// Versão cujo SQL falhou.
        version: Version,
        /// Slug do arquivo que falhou; é o mesmo identificador do log.
        slug: Slug,
        /// Erro devolvido pelo executor.
        source: SqlError,
    },
}

impl MigrateError {
    /// Código de saída do processo para esta falha.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_)
            | Self::Connect(_)
            | Self::Source(_)
            | Self::WrongRole { .. }
            | Self::WrongServer { .. }
            | Self::Ledger(_) => 2,
            Self::LockBusy { .. } => 3,
            Self::Drift(_) | Self::SetInvalid(_) => 4,
            Self::Sql { .. } => 5,
        }
    }
}

impl fmt::Display for MigrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(source) => write!(f, "configuração: {source}"),
            Self::Connect(source) => write!(f, "conexão: {source}"),
            Self::Source(source) => write!(f, "série: {source}"),
            Self::WrongRole { found, expected } => {
                write!(f, "esperado {expected}, encontrado {found}")
            }
            Self::WrongServer { found, expected } => {
                write!(f, "esperado PostgreSQL {expected}, encontrado {found}")
            }
            Self::SetInvalid(source) => write!(f, "série inválida: {source}"),
            Self::LockBusy { waited } => write!(
                f,
                "outro processo está migrando (esperei {waited:?}); verifique pg_locks"
            ),
            Self::Drift(findings) => {
                f.write_str("drift entre disco e ledger:")?;
                for drift in findings {
                    write!(
                        f,
                        "\n  {} {}",
                        drift.version,
                        match drift.kind {
                            DriftKind::Checksum => "checksum",
                            DriftKind::Slug => "slug",
                            DriftKind::MissingFile => "arquivo ausente",
                        }
                    )?;
                }
                Ok(())
            }
            Self::Ledger(source) => write!(f, "ledger: {source}"),
            Self::Sql {
                version,
                slug,
                source,
            } => write!(f, "arquivo {version}_{slug}: {source}"),
        }
    }
}

impl std::error::Error for MigrateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(source) => Some(source),
            Self::Connect(source) => Some(source),
            Self::Source(source) => Some(source),
            Self::SetInvalid(source) => Some(source),
            Self::Ledger(source) => Some(source),
            Self::Sql { source, .. } => Some(source),
            Self::WrongRole { .. }
            | Self::WrongServer { .. }
            | Self::LockBusy { .. }
            | Self::Drift(_) => None,
        }
    }
}
mod resto;
pub use resto::*;
