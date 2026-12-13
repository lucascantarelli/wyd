use super::ErroMigracao;
use crate::migracao::porta::fonte::ErroFonte;
use crate::migracao::porta::historico::ErroHistorico;
use crate::migracao::serie::conjunto::ErroConjunto;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
/// Configuração inválida.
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

impl From<ConfigError> for ErroMigracao {
    fn from(source: ConfigError) -> Self {
        Self::Config(source)
    }
}

impl From<ConnectError> for ErroMigracao {
    fn from(source: ConnectError) -> Self {
        Self::Connect(source)
    }
}

impl From<ErroFonte> for ErroMigracao {
    fn from(source: ErroFonte) -> Self {
        Self::Fonte(source)
    }
}

impl From<ErroConjunto> for ErroMigracao {
    fn from(source: ErroConjunto) -> Self {
        Self::SetInvalid(source)
    }
}

impl From<ErroHistorico> for ErroMigracao {
    fn from(source: ErroHistorico) -> Self {
        Self::Historico(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migracao::porta::unidade_de_trabalho::ErroSql;
    use crate::migracao::serie::conjunto::ErroConjunto;
    use crate::migracao::serie::plano::{Desvio, TipoDesvio};
    use crate::migracao::serie::versao::{Slug, Versao};
    use std::path::PathBuf;

    const SEGREDO: &str = "segredo-do-teste";
    const DSN: &str = "postgres://wyd_migrator:segredo-do-teste@db.local:5432/wyd";

    fn versao(valor: u32) -> Versao {
        Versao::new(valor).expect("versão não nula")
    }

    /// Uma variante de cada braço do mapa de códigos.
    fn variantes() -> Vec<ErroMigracao> {
        vec![
            ErroMigracao::Config(ConfigError::MissingEnv {
                name: "WYD_DB_URL_MIGRATOR",
            }),
            ErroMigracao::Config(ConfigError::TimeoutOutOfRange {
                given: Duration::ZERO,
            }),
            ErroMigracao::Connect(ConnectError::driver_message(DSN)),
            ErroMigracao::Fonte(ErroFonte::Missing {
                path: PathBuf::from("/migrations"),
            }),
            ErroMigracao::WrongRole {
                found: "postgres".to_owned(),
                expected: "wyd_migrator",
            },
            ErroMigracao::WrongServer {
                found: "16.9".to_owned(),
                expected: 17,
            },
            ErroMigracao::SetInvalid(ErroConjunto::Empty),
            ErroMigracao::LockBusy {
                waited: Duration::from_millis(500),
            },
            ErroMigracao::Desvio(vec![
                Desvio {
                    version: versao(1),
                    kind: TipoDesvio::SomaVerificacao,
                },
                Desvio {
                    version: versao(2),
                    kind: TipoDesvio::MissingFile,
                },
            ]),
            ErroMigracao::Historico(ErroHistorico::Shape {
                detail: "coluna divergente".to_owned(),
            }),
            ErroMigracao::Sql {
                version: versao(3),
                slug: Slug::new("tres").expect("slug"),
                source: ErroSql::Server {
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
        let erro = ErroMigracao::Fonte(ErroFonte::Missing {
            path: PathBuf::from("/migrations"),
        });
        assert!(erro.to_string().contains("/migrations"));
        assert_eq!(erro.exit_code(), 2);
    }

    #[test]
    fn drift_display_lists_all() {
        let texto = ErroMigracao::Desvio(vec![
            Desvio {
                version: versao(1),
                kind: TipoDesvio::SomaVerificacao,
            },
            Desvio {
                version: versao(2),
                kind: TipoDesvio::MissingFile,
            },
        ])
        .to_string();
        assert!(texto.contains("checksum"), "{texto}");
        assert!(texto.contains("arquivo ausente"), "{texto}");
    }

    #[test]
    fn wrong_role_names_both() {
        let texto = ErroMigracao::WrongRole {
            found: "postgres".to_owned(),
            expected: "wyd_migrator",
        }
        .to_string();
        assert!(texto.contains("postgres"));
        assert!(texto.contains("wyd_migrator"));
    }

    #[test]
    fn sql_error_carries_version_and_slug() {
        let texto = ErroMigracao::Sql {
            version: versao(12),
            slug: Slug::new("game_session").expect("slug"),
            source: ErroSql::Server {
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
