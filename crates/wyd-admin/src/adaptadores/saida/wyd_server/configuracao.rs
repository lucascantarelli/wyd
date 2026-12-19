//! Configuração do cliente de controle remoto.

use crate::dominio::controle::transmissao::CANAL_MAX;
use crate::dominio::controle::transmissao::CANAL_MIN;
use crate::dominio::controle::transmissao::GRUPO_MAX;
use crate::dominio::controle::transmissao::GRUPO_MIN;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

/// Prazo do ack do controle remoto por destino (1,5 s); kick/broadcast têm
/// orçamento total de 3,5 s (2 s de transação + 1,5 s de ack).
pub const PRAZO_CONTROLE: Duration = Duration::from_millis(1500);

/// Variável com a CA interna que assina o certificado do `wyd-server`.
pub const CA_ENV: &str = "WYD_SERVER_CONTROL_TLS_CA";
/// Variável com o certificado de cliente do `wyd-admin`.
pub const CLIENT_CERT_ENV: &str = "WYD_SERVER_CONTROL_TLS_CLIENT_CERT";
/// Variável com a chave privada do cliente do `wyd-admin`.
pub const CLIENT_KEY_ENV: &str = "WYD_SERVER_CONTROL_TLS_CLIENT_KEY";

/// Material TLS carregado do ambiente e usado nas conexões do controle.
#[derive(Clone)]
pub struct MaterialTls {
    pub(crate) ca_pem: Vec<u8>,
    pub(crate) cert_pem: Vec<u8>,
    pub(crate) key_pem: Vec<u8>,
}

impl fmt::Debug for MaterialTls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MaterialTls(<redigido>)")
    }
}

/// Configuração do canal de controle, carregada do ambiente.
#[derive(Clone)]
pub struct ConfigControle {
    pub(crate) token: String,
    pub(crate) destinos: BTreeMap<(i16, i16), String>,
    pub(crate) tls: Option<MaterialTls>,
}

impl fmt::Debug for ConfigControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigControle")
            .field("destinos", &self.destinos.keys().collect::<Vec<_>>())
            .field("token", &"<redigido>")
            .field("tls", &self.tls.is_some())
            .finish()
    }
}

/// Erro de configuração do elo de controle.
///
/// A mensagem nomeia a variável, nunca repete URL com credencial ou o token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroConfigControle {
    /// `WYD_SERVER_CONTROL_URLS` tem item fora do formato `grupo:canal=https://...`.
    Entrada,
    /// Há destino configurado sem `WYD_SERVER_CONTROL_TOKEN`.
    TokenAusente,
    /// Há destino configurado sem CA, certificado ou chave do cliente.
    TlsAusente,
    /// O material TLS não pôde ser lido ou é inválido.
    TlsInvalido,
    /// O cliente HTTP não pôde ser construído.
    Cliente,
}

impl fmt::Display for ErroConfigControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroConfigControle::Entrada => write!(
                f,
                "WYD_SERVER_CONTROL_URLS invalida: use grupo:canal=https://host/caminho"
            ),
            ErroConfigControle::TokenAusente => {
                write!(
                    f,
                    "WYD_SERVER_CONTROL_TOKEN ausente com destinos configurados"
                )
            }
            ErroConfigControle::TlsAusente => write!(
                f,
                "{CA_ENV}, {CLIENT_CERT_ENV} ou {CLIENT_KEY_ENV} ausente com destinos configurados"
            ),
            ErroConfigControle::TlsInvalido => write!(
                f,
                "material TLS invalido em {CA_ENV}, {CLIENT_CERT_ENV} ou {CLIENT_KEY_ENV}"
            ),
            ErroConfigControle::Cliente => write!(f, "falha ao construir o cliente de controle"),
        }
    }
}

impl std::error::Error for ErroConfigControle {}

impl ConfigControle {
    /// Lê `WYD_SERVER_CONTROL_URLS`, `WYD_SERVER_CONTROL_TOKEN` e o material TLS do cliente.
    ///
    /// Variáveis ausentes produzem um cliente sem destinos; nesse estado o
    /// kick/broadcast responde `503 ADM_SERVER_UNAVAILABLE` sem escrita.
    pub fn do_ambiente() -> Result<Self, ErroConfigControle> {
        let urls = std::env::var("WYD_SERVER_CONTROL_URLS").unwrap_or_default();
        let token = std::env::var("WYD_SERVER_CONTROL_TOKEN").unwrap_or_default();
        let mut config = Self::de_texto(&urls, &token)?;
        if !config.destinos.is_empty() {
            let ca = ler_arquivo(CA_ENV)?;
            let cert = ler_arquivo(CLIENT_CERT_ENV)?;
            let key = ler_arquivo(CLIENT_KEY_ENV)?;
            config.tls = Some(MaterialTls {
                ca_pem: ca,
                cert_pem: cert,
                key_pem: key,
            });
        }
        Ok(config)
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
            if parsed.scheme() != "https"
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
            tls: None,
        })
    }

    /// Anexa o material TLS do cliente (CA raiz, certificado e chave PEM).
    #[must_use]
    pub fn com_tls(
        mut self,
        ca_pem: impl Into<Vec<u8>>,
        cert_pem: impl Into<Vec<u8>>,
        key_pem: impl Into<Vec<u8>>,
    ) -> Self {
        self.tls = Some(MaterialTls {
            ca_pem: ca_pem.into(),
            cert_pem: cert_pem.into(),
            key_pem: key_pem.into(),
        });
        self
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

fn ler_arquivo(variavel: &str) -> Result<Vec<u8>, ErroConfigControle> {
    let caminho = std::env::var(variavel)
        .ok()
        .map(|valor| valor.trim().to_owned())
        .filter(|valor| !valor.is_empty())
        .ok_or(ErroConfigControle::TlsAusente)?;
    std::fs::read(&caminho).map_err(|_| ErroConfigControle::TlsInvalido)
}
