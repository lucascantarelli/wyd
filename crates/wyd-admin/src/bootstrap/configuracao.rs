//! Ambiente do processo: a única camada que lê variável.

use crate::adaptadores::saida::wyd_server::configuracao::{ConfigControle, ErroConfigControle};
use crate::dominio::papel::Papel;
use std::env;
use std::fmt;

/// Endereço de escuta padrão de desenvolvimento.
pub const BIND_PADRAO: &str = "127.0.0.1:7600";

/// Configuração lida do ambiente.
#[derive(Debug, Clone)]
pub struct Configuracao {
    /// Endereço de escuta (`WYD_GATEWAY_BIND`).
    pub endereco: String,
    /// DSN do papel `wyd_admin` (`WYD_DB_URL_ADMIN`).
    pub dsn: String,
    /// Mapa de controle do `wyd-server`.
    pub controle: ConfigControle,
    /// Tokens de serviço aceitos e o papel de cada um.
    pub tokens: Vec<(String, Papel)>,
}

/// Falha ao ler o ambiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroConfiguracao {
    /// `WYD_DB_URL_ADMIN` ausente ou vazia.
    DsnAusente,
    /// `WYD_SERVER_CONTROL_URLS` ou o token estão malformados.
    Controle(ErroConfigControle),
}

impl fmt::Display for ErroConfiguracao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DsnAusente => write!(f, "dsn_ausente variavel=WYD_DB_URL_ADMIN"),
            Self::Controle(erro) => write!(f, "controle erro={erro}"),
        }
    }
}

impl std::error::Error for ErroConfiguracao {}

/// Lê o ambiente do processo.
pub fn do_ambiente() -> Result<Configuracao, ErroConfiguracao> {
    let endereco = env::var("WYD_GATEWAY_BIND").unwrap_or_else(|_| String::from(BIND_PADRAO));
    let dsn = match env::var("WYD_DB_URL_ADMIN") {
        Ok(dsn) if !dsn.trim().is_empty() => dsn,
        _ => return Err(ErroConfiguracao::DsnAusente),
    };
    let controle = ConfigControle::do_ambiente().map_err(ErroConfiguracao::Controle)?;
    let tokens = tokens_de_ambiente();
    Ok(Configuracao {
        endereco,
        dsn,
        controle,
        tokens,
    })
}

fn tokens_de_ambiente() -> Vec<(String, Papel)> {
    let mut tokens = Vec::new();
    for (variavel, papel) in [
        ("WYD_ADMIN_SERVICE_TOKEN", Papel::Admin),
        ("WYD_ADMIN_SERVICE_TOKEN_NEXT", Papel::Admin),
        ("WYD_ADMIN_SERVICE_TOKEN_MODERATOR", Papel::Moderator),
        ("WYD_ADMIN_SERVICE_TOKEN_MEMBER", Papel::Member),
    ] {
        if let Ok(token) = env::var(variavel) {
            let token = token.trim();
            if !token.is_empty() {
                tokens.push((token.to_string(), papel));
            }
        }
    }
    tokens
}
