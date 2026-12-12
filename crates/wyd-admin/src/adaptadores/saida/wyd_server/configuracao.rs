//! Configuração do cliente de controle remoto.

use crate::dominio::controle::transmissao::CANAL_MAX;
use crate::dominio::controle::transmissao::CANAL_MIN;
use crate::dominio::controle::transmissao::GRUPO_MAX;
use crate::dominio::controle::transmissao::GRUPO_MIN;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

/// Prazo do ack do controle remoto (3,5 s de orçamento, 1,5 s por destino).
pub const PRAZO_CONTROLE: Duration = Duration::from_millis(1500);

/// Configuração do canal de controle, carregada do ambiente.
#[derive(Clone)]
pub struct ConfigControle {
    pub(crate) token: String,
    pub(crate) destinos: BTreeMap<(i16, i16), String>,
}

impl fmt::Debug for ConfigControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigControle")
            .field("destinos", &self.destinos.keys().collect::<Vec<_>>())
            .field("token", &"<redigido>")
            .finish()
    }
}

/// Erro de configuração do elo de controle.
///
/// A mensagem nomeia a variável, nunca repete URL com credencial ou o token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroConfigControle {
    /// `WYD_SERVER_CONTROL_URLS` tem item fora do formato `grupo:canal=URL`.
    Entrada,
    /// Há destino configurado sem `WYD_SERVER_CONTROL_TOKEN`.
    TokenAusente,
    /// O cliente HTTP não pôde ser construído.
    Cliente,
}

impl fmt::Display for ErroConfigControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroConfigControle::Entrada => write!(
                f,
                "WYD_SERVER_CONTROL_URLS invalida: use grupo:canal=http(s)://host/caminho"
            ),
            ErroConfigControle::TokenAusente => {
                write!(
                    f,
                    "WYD_SERVER_CONTROL_TOKEN ausente com destinos configurados"
                )
            }
            ErroConfigControle::Cliente => write!(f, "falha ao construir o cliente de controle"),
        }
    }
}

impl std::error::Error for ErroConfigControle {}

impl ConfigControle {
    /// Lê `WYD_SERVER_CONTROL_URLS` e `WYD_SERVER_CONTROL_TOKEN`.
    ///
    /// Variáveis ausentes produzem um cliente sem destinos; nesse estado o
    /// kick/broadcast responde `503 ADM_SERVER_UNAVAILABLE` sem escrita.
    pub fn do_ambiente() -> Result<Self, ErroConfigControle> {
        let urls = std::env::var("WYD_SERVER_CONTROL_URLS").unwrap_or_default();
        let token = std::env::var("WYD_SERVER_CONTROL_TOKEN").unwrap_or_default();
        Self::de_texto(&urls, &token)
    }

    /// Interpreta o mapa e o segredo já lidos (forma usada pelos testes).
    pub fn de_texto(urls: &str, token: &str) -> Result<Self, ErroConfigControle> {
        let mut destinos = BTreeMap::new();
        for item in urls
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
        {
            let (chave, url) = item.split_once('=').ok_or(ErroConfigControle::Entrada)?;
            let (grupo, canal) = chave.split_once(':').ok_or(ErroConfigControle::Entrada)?;
            let grupo: i16 = grupo.parse().map_err(|_| ErroConfigControle::Entrada)?;
            let canal: i16 = canal.parse().map_err(|_| ErroConfigControle::Entrada)?;
            if !(GRUPO_MIN..=GRUPO_MAX).contains(&grupo)
                || !(CANAL_MIN..=CANAL_MAX).contains(&canal)
            {
                return Err(ErroConfigControle::Entrada);
            }
            let url = url.trim();
            if url.is_empty() || url.chars().any(char::is_whitespace) {
                return Err(ErroConfigControle::Entrada);
            }
            let parsed = reqwest::Url::parse(url).map_err(|_| ErroConfigControle::Entrada)?;
            if !matches!(parsed.scheme(), "http" | "https")
                || parsed.host_str().is_none()
                || !parsed.username().is_empty()
                || parsed.password().is_some()
            {
                return Err(ErroConfigControle::Entrada);
            }
            if destinos.insert((grupo, canal), url.to_string()).is_some() {
                return Err(ErroConfigControle::Entrada);
            }
        }
        if !destinos.is_empty() && token.trim().is_empty() {
            return Err(ErroConfigControle::TokenAusente);
        }
        Ok(Self {
            token: token.trim().to_string(),
            destinos,
        })
    }

    /// URL do processo de um canal, quando configurada.
    pub fn destino(&self, group_id: i16, channel: i16) -> Option<&str> {
        self.destinos.get(&(group_id, channel)).map(String::as_str)
    }

    /// Todos os destinos configurados, em ordem estável de grupo/canal.
    pub fn destinos(&self) -> impl Iterator<Item = ((i16, i16), &str)> {
        self.destinos
            .iter()
            .map(|((grupo, canal), url)| ((*grupo, *canal), url.as_str()))
    }
}
