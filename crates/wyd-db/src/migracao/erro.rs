//! Erro único do runner e mapa de códigos de saída.

use crate::migracao::serie::plano::{Drift, DriftKind};
use crate::migracao::serie::conjunto::SetError;
use crate::migracao::serie::versao::{Slug, Version};
use crate::migracao::porta::historico::LedgerError;
use crate::migracao::porta::fonte::SourceError;
use crate::migracao::porta::unidade_de_trabalho::SqlError;
use std::fmt;
use std::time::Duration;
use thiserror::Error;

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

/// Configuração inválida.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    /// O timeout do lock está fora da faixa aceita.
    #[error("lock_timeout fora da faixa: {given:?}")]
    TimeoutOutOfRange {
        /// Valor recebido na configuração.
        given: Duration,
    },
    /// Uma variável de ambiente obrigatória não foi definida.
    #[error("variável de ambiente ausente: {name}")]
    MissingEnv {
        /// Nome da variável ausente.
        name: &'static str,
    },
}

/// Falha de conexão com o PostgreSQL, já sem DSN.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConnectError {
    /// A conexão foi recusada pelo servidor.
    #[error("não conectou: {detail}")]
    Refused {
        /// Detalhe do erro, sem DSN.
        detail: String,
    },
    /// O pool de conexões não abriu.
    #[error("não abriu o pool: {detail}")]
    Pool {
        /// Detalhe do erro, sem DSN.
        detail: String,
    },
}

impl ConnectError {
    /// Monta a falha a partir da mensagem crua do driver, já redigida.
    ///
    /// O driver pode repetir a DSN inteira na mensagem; a redação troca qualquer
    /// `esquema://…` por `[dsn redigida]` antes de guardar, para que `Display` e
    /// `Debug` nunca carreguem a senha.
    #[must_use]
    pub fn driver_message(raw: impl AsRef<str>) -> Self {
        Self::Refused {
            detail: redigir_dsn(raw.as_ref()),
        }
    }
}

/// Substitui cada token de DSN por um marcador, preservando o resto do texto.
///
/// É o ponto único de redação do crate: adapters que recebem mensagem de driver
/// chamam esta função antes de guardar o detalhe.
pub(crate) fn redigir_dsn(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(pos) = resto.find("://") {
        let inicio = resto[..pos]
            .rfind(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .map_or(0, |indice| indice + 1);
        saida.push_str(&resto[..inicio]);
        saida.push_str("[dsn redigida]");
        resto = match resto[pos..].find(char::is_whitespace) {
            Some(fim) => &resto[pos + fim..],
            None => "",
        };
    }
    saida.push_str(resto);
    saida
}

impl From<ConfigError> for MigrateError {
    fn from(source: ConfigError) -> Self {
        Self::Config(source)
    }
}

impl From<ConnectError> for MigrateError {
    fn from(source: ConnectError) -> Self {
        Self::Connect(source)
    }
}

impl From<SourceError> for MigrateError {
    fn from(source: SourceError) -> Self {
        Self::Source(source)
    }
}

impl From<SetError> for MigrateError {
    fn from(source: SetError) -> Self {
        Self::SetInvalid(source)
    }
}

impl From<LedgerError> for MigrateError {
    fn from(source: LedgerError) -> Self {
        Self::Ledger(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migracao::serie::plano::DriftKind;
    use crate::migracao::serie::conjunto::SetError;
    use crate::migracao::porta::unidade_de_trabalho::SqlError;
    use std::path::PathBuf;

    const SEGREDO: &str = "segredo-do-teste";
    const DSN: &str = "postgres://wyd_migrator:segredo-do-teste@db.local:5432/wyd";

    fn versao(valor: u32) -> Version {
        Version::new(valor).expect("versão não nula")
    }

    /// Uma variante de cada braço do mapa de códigos.
    fn variantes() -> Vec<MigrateError> {
        vec![
            MigrateError::Config(ConfigError::MissingEnv {
                name: "WYD_DB_URL_MIGRATOR",
            }),
            MigrateError::Config(ConfigError::TimeoutOutOfRange {
                given: Duration::ZERO,
            }),
            MigrateError::Connect(ConnectError::driver_message(DSN)),
            MigrateError::Source(SourceError::Missing {
                path: PathBuf::from("/migrations"),
            }),
            MigrateError::WrongRole {
                found: "postgres".to_owned(),
                expected: "wyd_migrator",
            },
            MigrateError::WrongServer {
                found: "16.9".to_owned(),
                expected: 17,
            },
            MigrateError::SetInvalid(SetError::Empty),
            MigrateError::LockBusy {
                waited: Duration::from_millis(500),
            },
            MigrateError::Drift(vec![
                Drift {
                    version: versao(1),
                    kind: DriftKind::Checksum,
                },
                Drift {
                    version: versao(2),
                    kind: DriftKind::MissingFile,
                },
            ]),
            MigrateError::Ledger(LedgerError::Shape {
                detail: "coluna divergente".to_owned(),
            }),
            MigrateError::Sql {
                version: versao(3),
                slug: Slug::new("tres").expect("slug"),
                source: SqlError::Server {
                    sqlstate: Some("42P01".to_owned()),
                    message: "relation does not exist".to_owned(),
                },
            },
        ]
    }

    #[test]
    fn exit_codes_are_fixed() {
        let esperado = [2, 2, 2, 2, 2, 2, 4, 3, 4, 2, 5];
        let erros = variantes();
        assert_eq!(
            erros.len(),
            esperado.len(),
            "o teste precisa cobrir cada braço"
        );
        for (erro, codigo) in erros.iter().zip(esperado) {
            assert_eq!(erro.exit_code(), codigo, "{erro:?}");
        }
    }

    #[test]
    fn source_error_keeps_path() {
        let erro = MigrateError::Source(SourceError::Missing {
            path: PathBuf::from("/migrations"),
        });
        assert!(erro.to_string().contains("/migrations"));
        assert_eq!(erro.exit_code(), 2);
    }

    #[test]
    fn drift_display_lists_all() {
        let texto = MigrateError::Drift(vec![
            Drift {
                version: versao(1),
                kind: DriftKind::Checksum,
            },
            Drift {
                version: versao(2),
                kind: DriftKind::MissingFile,
            },
        ])
        .to_string();
        assert!(texto.contains("checksum"), "{texto}");
        assert!(texto.contains("arquivo ausente"), "{texto}");
    }

    #[test]
    fn wrong_role_names_both() {
        let texto = MigrateError::WrongRole {
            found: "postgres".to_owned(),
            expected: "wyd_migrator",
        }
        .to_string();
        assert!(texto.contains("postgres"));
        assert!(texto.contains("wyd_migrator"));
    }

    #[test]
    fn sql_error_carries_version_and_slug() {
        let texto = MigrateError::Sql {
            version: versao(12),
            slug: Slug::new("game_session").expect("slug"),
            source: SqlError::Server {
                sqlstate: Some("42P01".to_owned()),
                message: "relation does not exist".to_owned(),
            },
        }
        .to_string();
        assert!(
            texto.starts_with(&format!("arquivo {}_game_session", versao(12))),
            "{texto}"
        );
        assert!(!texto.contains("CREATE TABLE"), "vazou SQL: {texto}");
    }

    #[test]
    fn nenhuma_saida_imprime_dsn_ou_sql() {
        for erro in variantes() {
            let saidas = [erro.to_string(), format!("{erro:?}")];
            for saida in &saidas {
                assert!(!saida.contains(SEGREDO), "vazou a senha: {saida}");
                assert!(!saida.contains("postgres://"), "vazou a DSN: {saida}");
                assert!(!saida.contains("CREATE TABLE"), "vazou SQL: {saida}");
            }
            let mut atual: Option<&(dyn std::error::Error + 'static)> =
                std::error::Error::source(&erro);
            while let Some(causa) = atual {
                let texto = causa.to_string();
                assert!(!texto.contains(SEGREDO), "vazou a senha na cadeia: {texto}");
                assert!(
                    !texto.contains("postgres://"),
                    "vazou a DSN na cadeia: {texto}"
                );
                atual = causa.source();
            }
        }
    }

    #[test]
    fn driver_message_redige_a_dsn() {
        let erro = ConnectError::driver_message(format!("não conectou em {DSN}: senha recusada"));
        let texto = format!("{erro} {erro:?}");
        assert!(texto.contains("[dsn redigida]"), "{texto}");
        assert!(!texto.contains(SEGREDO), "{texto}");
        assert!(texto.contains("senha recusada"), "preserva o diagnóstico");
    }
}
