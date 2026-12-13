//! Erro único do runner e mapa de códigos de saída.

use crate::migracao::porta::fonte::ErroFonte;
use crate::migracao::porta::historico::ErroHistorico;
use crate::migracao::porta::unidade_de_trabalho::ErroSql;
use crate::migracao::serie::conjunto::ErroConjunto;
use crate::migracao::serie::plano::{Desvio, TipoDesvio};
use crate::migracao::serie::versao::{Slug, Versao};
use std::fmt;
use std::time::Duration;
/// Resultado do runner.
pub type Result<T> = std::result::Result<T, ErroMigracao>;

/// Falha do runner.
#[non_exhaustive]
#[derive(Debug)]
pub enum ErroMigracao {
    /// Configuração inválida antes de tocar o banco.
    Config(ConfigError),
    /// Falha ao abrir a conexão com o PostgreSQL.
    Connect(ConnectError),
    /// Falha ao ler a série do disco.
    Fonte(ErroFonte),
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
    SetInvalid(ErroConjunto),
    /// Outro processo mantém o advisory lock da série.
    LockBusy {
        /// Tempo esperado antes de desistir.
        waited: Duration,
    },
    /// O disco e o ledger divergem.
    Desvio(Vec<Desvio>),
    /// Falha de leitura ou de forma do ledger.
    Historico(ErroHistorico),
    /// Falha ao executar o SQL de uma versão.
    Sql {
        /// Versão cujo SQL falhou.
        version: Versao,
        /// Slug do arquivo que falhou; é o mesmo identificador do log.
        slug: Slug,
        /// Erro devolvido pelo executor.
        source: ErroSql,
    },
}

impl ErroMigracao {
    /// Código de saída do processo para esta falha.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_)
            | Self::Connect(_)
            | Self::Fonte(_)
            | Self::WrongRole { .. }
            | Self::WrongServer { .. }
            | Self::Historico(_) => 2,
            Self::LockBusy { .. } => 3,
            Self::Desvio(_) | Self::SetInvalid(_) => 4,
            Self::Sql { .. } => 5,
        }
    }
}

impl fmt::Display for ErroMigracao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(source) => write!(f, "configuração: {source}"),
            Self::Connect(source) => write!(f, "conexão: {source}"),
            Self::Fonte(source) => write!(f, "série: {source}"),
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
            Self::Desvio(findings) => {
                f.write_str("drift entre disco e ledger:")?;
                for drift in findings {
                    write!(
                        f,
                        "\n  {} {}",
                        drift.version,
                        match drift.kind {
                            TipoDesvio::SomaVerificacao => "checksum",
                            TipoDesvio::Slug => "slug",
                            TipoDesvio::MissingFile => "arquivo ausente",
                        }
                    )?;
                }
                Ok(())
            }
            Self::Historico(source) => write!(f, "ledger: {source}"),
            Self::Sql {
                version,
                slug,
                source,
            } => write!(f, "arquivo {version}_{slug}: {source}"),
        }
    }
}

impl std::error::Error for ErroMigracao {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(source) => Some(source),
            Self::Connect(source) => Some(source),
            Self::Fonte(source) => Some(source),
            Self::SetInvalid(source) => Some(source),
            Self::Historico(source) => Some(source),
            Self::Sql { source, .. } => Some(source),
            Self::WrongRole { .. }
            | Self::WrongServer { .. }
            | Self::LockBusy { .. }
            | Self::Desvio(_) => None,
        }
    }
}
mod resto;
pub use resto::*;
