//! Composição: liga porta a adaptador e monta o grafo do processo.

use super::configuracao::{Configuracao, ErroConfiguracao};
use crate::adaptadores::entrada::http::autenticacao::ConfigAuth;
use crate::adaptadores::saida::wyd_server::cliente_controle::ClienteControle;
use crate::bootstrap::banco::Banco;
use crate::infra::relogio::RelogioSistema;
use std::fmt;

/// Grafo pronto do processo.
pub struct Composicao {
    /// Pool e transações do papel `wyd_admin`.
    pub banco: Banco,
    /// Cliente do canal de controle do `wyd-server`.
    pub controle: ClienteControle,
    /// Token de serviço e papéis aceitos.
    pub auth: ConfigAuth,
    /// Relógio da porta de tempo.
    pub relogio: RelogioSistema,
}

/// Falha ao montar o grafo.
#[derive(Debug)]
pub enum ErroComposicao {
    /// O pool não abriu.
    Banco(String),
    /// O cliente de controle não foi montado.
    Controle(ErroConfiguracao),
    /// Nenhum token de serviço de admin foi configurado.
    AuthAusente,
}

impl fmt::Display for ErroComposicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Banco(erro) => write!(f, "banco erro={erro}"),
            Self::Controle(erro) => write!(f, "{erro}"),
            Self::AuthAusente => write!(f, "token_ausente variavel=WYD_ADMIN_SERVICE_TOKEN"),
        }
    }
}

impl std::error::Error for ErroComposicao {}

/// Monta o grafo a partir da configuração já lida.
///
/// O cliente de controle é montado antes do banco para que material TLS ausente
/// ou inválido derrube o boot sem depender de conexão PostgreSQL.
pub async fn montar(config: &Configuracao) -> Result<Composicao, ErroComposicao> {
    let controle = ClienteControle::novo(config.controle.clone())
        .map_err(|erro| ErroComposicao::Controle(ErroConfiguracao::Controle(erro)))?;
    let banco = Banco::conectar(&config.dsn)
        .await
        .map_err(|erro| ErroComposicao::Banco(erro.to_string()))?;
    let auth = ConfigAuth::new(config.tokens.clone());
    if !auth.tem_papel(crate::dominio::papel::Papel::Admin) {
        return Err(ErroComposicao::AuthAusente);
    }
    Ok(Composicao {
        banco,
        controle,
        auth,
        relogio: RelogioSistema::novo(),
    })
}
