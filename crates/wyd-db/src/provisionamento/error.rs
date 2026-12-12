//! Erro único do provisionamento.

use crate::provisionamento::dominio::plano::Drift;
use crate::provisionamento::porta::{CatalogError, ScriptError};
use thiserror::Error;

/// Resultado do provisionamento.
pub type Result<T> = std::result::Result<T, ProvisionError>;

/// Falha do provisionamento.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum ProvisionError {
    /// Configuração inválida antes de tocar o cluster.
    #[error("configuração: {0}")]
    Config(#[from] ProvisionConfigError),
    /// Falha ao ler o cluster.
    #[error("catálogo: {0}")]
    Catalog(#[from] CatalogError),
    /// Falha ao aplicar o script.
    #[error("script: {0}")]
    Script(#[from] ScriptError),
    /// Divergência que `apply` não corrige.
    #[error("drift de papéis: {0:?}")]
    Drift(Vec<Drift>),
}

impl ProvisionError {
    /// Código de saída do processo para esta falha; `3` é do `render --check` no binário.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Drift(_) => 4,
            Self::Config(_) | Self::Catalog(_) | Self::Script(_) => 2,
        }
    }
}

/// Falha de configuração do provisionamento.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProvisionConfigError {
    /// Uma variável de ambiente obrigatória não foi definida.
    #[error("variável de ambiente ausente: {name}")]
    MissingEnv {
        /// Nome da variável ausente.
        name: &'static str,
    },
    /// A DSN não passou no parse; o motivo guardado nunca repete o valor.
    #[error("DSN inválida: {detail}")]
    InvalidDsn {
        /// Motivo do parse, sem a DSN.
        detail: String,
    },
}

impl ProvisionConfigError {
    /// Classifica uma DSN crua sem guardar o valor recebido.
    ///
    /// A senha viaja dentro da DSN; por isso o erro guarda só o motivo, e
    /// `Display`/`Debug` nunca repetem o texto de entrada.
    #[must_use]
    pub fn invalid_dsn(raw: &str) -> Self {
        let detail = if raw.trim().is_empty() {
            "vazia"
        } else if !(raw.starts_with("postgres://") || raw.starts_with("postgresql://")) {
            "esquema não aceito"
        } else {
            "formato não reconhecido"
        };
        Self::InvalidDsn {
            detail: detail.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provisionamento::dominio::plano::DriftKind;

    const SEGREDO: &str = "segredo-do-teste";
    const DSN: &str = "postgres://wyd_admin:segredo-do-teste@db.local:5432/wyd";

    fn drift() -> Drift {
        Drift {
            role: "wyd_game",
            kind: DriftKind::Login {
                expected: true,
                found: false,
            },
        }
    }

    fn variantes() -> Vec<ProvisionError> {
        vec![
            ProvisionError::Config(ProvisionConfigError::MissingEnv {
                name: "WYD_PROVISION_DSN",
            }),
            ProvisionError::Config(ProvisionConfigError::invalid_dsn(DSN)),
            ProvisionError::Catalog(CatalogError::Connect {
                detail: "não conectou ao cluster".to_owned(),
            }),
            ProvisionError::Script(ScriptError::Query {
                detail: "permissão negada".to_owned(),
                position: Some(12),
            }),
            ProvisionError::Drift(vec![drift()]),
        ]
    }

    #[test]
    fn config_exits_2() {
        let erro = ProvisionError::Config(ProvisionConfigError::MissingEnv {
            name: "WYD_PROVISION_DSN",
        });
        assert_eq!(erro.exit_code(), 2);
        assert!(erro.to_string().contains("WYD_PROVISION_DSN"));
    }

    #[test]
    fn drift_exits_4() {
        let erro = ProvisionError::Drift(vec![drift()]);
        assert_eq!(erro.exit_code(), 4);
        assert!(erro.to_string().contains("wyd_game"));
    }

    #[test]
    fn exit_code_covers_every_variant() {
        let esperado = [2, 2, 2, 2, 4];
        let erros = variantes();
        assert_eq!(erros.len(), esperado.len());
        for (erro, codigo) in erros.iter().zip(esperado) {
            assert_eq!(erro.exit_code(), codigo, "{erro:?}");
        }
    }

    #[test]
    fn invalid_dsn_nao_repete_o_valor() {
        let erro = ProvisionConfigError::invalid_dsn(DSN);
        let texto = format!("{erro} {erro:?}");
        assert!(!texto.contains(SEGREDO), "{texto}");
        assert!(!texto.contains("postgres://"), "{texto}");
        assert!(texto.contains("formato não reconhecido"), "{texto}");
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
}
