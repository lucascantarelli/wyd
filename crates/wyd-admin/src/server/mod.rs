//! Cliente do canal de controle do `wyd-server` (ADM-08, `LAC-ADM-03`).
//!
//! O admin chama `POST /internal/v1/control` no processo do canal e só trata a
//! ação como concluída depois do ack `200 { "delivered_to": n }`. O mapa
//! `canal → URL` vem de `WYD_SERVER_CONTROL_URLS`; o segredo do elo vem de
//! `WYD_SERVER_CONTROL_TOKEN` e nunca é impresso. O prazo de cada chamada é
//! 1,5 s (C4 §6).
//!
//! Formato da configuração (não é dado de banco):
//!
//! ```text
//! WYD_SERVER_CONTROL_URLS=1:1=http://127.0.0.1:7101/internal/v1/control,1:2=http://127.0.0.1:7102/internal/v1/control
//! ```
//!
//! A URL é o endpoint completo. `https://` é aceito; `http://` fica restrito à
//! rede interna/loopback do deploy, como o contrato de transporte exige.
//!
//! Corpo enviado:
//!
//! ```json
//! { "action": "kick", "session_id": 88 }
//! { "action": "broadcast", "message": "…", "scope": { "group_id": 1, "channel": 2 } }
//! { "action": "broadcast", "message": "…", "scope": { "all": true } }
//! ```
//!
//! No broadcast `all`, o admin fala com todos os processos configurados em
//! paralelo e soma os `delivered_to`. Qualquer processo sem ack invalida a
//! operação inteira (`503`/`504`) e nenhuma auditoria é gravada.

use crate::acoes::controle::{
    ErroTransporteControle, EscopoBroadcast, CANAL_MAX, CANAL_MIN, GRUPO_MAX, GRUPO_MIN,
};
use async_trait::async_trait;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::timeout;

/// Prazo do elo admin → `wyd-server` (C4 §6).
pub const PRAZO_CONTROLE: Duration = Duration::from_millis(1500);

/// Configuração do canal de controle, carregada do ambiente.
#[derive(Clone)]
pub struct ConfigControle {
    token: String,
    destinos: BTreeMap<(i16, i16), String>,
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

/// Porta do canal de controle usada pelas ações e pelos dublês de teste.
#[async_trait]
pub trait CanalControle: Send + Sync {
    /// Pede o encerramento de uma sessão ao processo do canal.
    async fn kick(
        &self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Result<u32, ErroTransporteControle>;

    /// Envia uma mensagem a um canal ou a todos os processos configurados.
    async fn broadcast(
        &self,
        escopo: EscopoBroadcast,
        message: &str,
    ) -> Result<u32, ErroTransporteControle>;
}

/// Cliente HTTP do canal de controle.
#[derive(Clone)]
pub struct ClienteControle {
    config: ConfigControle,
    http: Option<reqwest::Client>,
}

impl fmt::Debug for ClienteControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClienteControle")
            .field("config", &self.config)
            .field("http", &self.http.is_some())
            .finish()
    }
}

impl ClienteControle {
    /// Constrói o cliente a partir da configuração já validada.
    pub fn novo(config: ConfigControle) -> Result<Self, ErroConfigControle> {
        let http = if config.destinos.is_empty() {
            None
        } else {
            Some(
                reqwest::Client::builder()
                    .timeout(PRAZO_CONTROLE)
                    .build()
                    .map_err(|_| ErroConfigControle::Cliente)?,
            )
        };
        Ok(Self { config, http })
    }

    /// Cliente sem destinos: toda ação falha como `503` sem tocar o banco.
    pub fn indisponivel() -> Self {
        Self {
            config: ConfigControle {
                token: String::new(),
                destinos: BTreeMap::new(),
            },
            http: None,
        }
    }

    async fn enviar(&self, url: &str, corpo: &Value) -> Result<u32, ErroTransporteControle> {
        let http = self
            .http
            .as_ref()
            .ok_or(ErroTransporteControle::Indisponivel)?;
        let chamada = async {
            let resposta = http
                .post(url)
                .header(AUTHORIZATION, format!("Bearer {}", self.config.token))
                .header(CONTENT_TYPE, "application/json")
                .body(corpo.to_string())
                .send()
                .await
                .map_err(erro_reqwest)?;
            let status = resposta.status();
            let texto = resposta.text().await.map_err(erro_reqwest)?;
            if !status.is_success() {
                return Err(ErroTransporteControle::Indisponivel);
            }
            let valor: Value = serde_json::from_str(&texto)
                .map_err(|_| ErroTransporteControle::RespostaInvalida)?;
            let entregues = valor
                .get("delivered_to")
                .and_then(Value::as_u64)
                .ok_or(ErroTransporteControle::RespostaInvalida)?;
            u32::try_from(entregues).map_err(|_| ErroTransporteControle::RespostaInvalida)
        };
        match timeout(PRAZO_CONTROLE, chamada).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroTransporteControle::Timeout),
        }
    }
}

#[async_trait]
impl CanalControle for ClienteControle {
    async fn kick(
        &self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Result<u32, ErroTransporteControle> {
        let url = self
            .config
            .destino(group_id, channel)
            .ok_or(ErroTransporteControle::Indisponivel)?;
        let entregues = self
            .enviar(url, &json!({ "action": "kick", "session_id": session_id }))
            .await?;
        if entregues == 0 {
            return Err(ErroTransporteControle::Indisponivel);
        }
        Ok(entregues)
    }

    async fn broadcast(
        &self,
        escopo: EscopoBroadcast,
        message: &str,
    ) -> Result<u32, ErroTransporteControle> {
        let corpo = |escopo: EscopoBroadcast| {
            json!({
                "action": "broadcast",
                "message": message,
                "scope": escopo.para_json(),
            })
        };
        match escopo {
            EscopoBroadcast::Canal { group_id, channel } => {
                let url = self
                    .config
                    .destino(group_id, channel)
                    .ok_or(ErroTransporteControle::Indisponivel)?;
                self.enviar(url, &corpo(escopo)).await
            }
            EscopoBroadcast::Todos => {
                if self.http.is_none() || self.config.destinos.is_empty() {
                    return Err(ErroTransporteControle::Indisponivel);
                }
                let mut tarefas = JoinSet::new();
                for ((grupo, canal), url) in self.config.destinos() {
                    let cliente = self.clone();
                    let url = url.to_string();
                    let corpo = corpo(escopo);
                    tarefas.spawn(async move {
                        cliente
                            .enviar(&url, &corpo)
                            .await
                            .map(|entregues| (grupo, canal, entregues))
                    });
                }
                let mut total: u32 = 0;
                while let Some(resultado) = tarefas.join_next().await {
                    match resultado {
                        Ok(Ok((_, _, entregues))) => {
                            total = total
                                .checked_add(entregues)
                                .ok_or(ErroTransporteControle::RespostaInvalida)?;
                        }
                        Ok(Err(erro)) => return Err(erro),
                        Err(_) => return Err(ErroTransporteControle::Indisponivel),
                    }
                }
                Ok(total)
            }
        }
    }
}

fn erro_reqwest(erro: reqwest::Error) -> ErroTransporteControle {
    if erro.is_timeout() {
        ErroTransporteControle::Timeout
    } else {
        ErroTransporteControle::Indisponivel
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn servidor_fake(
        entregues: u32,
        corpo_esperado: Value,
    ) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut dados = Vec::new();
            let mut buffer = [0u8; 4096];
            loop {
                let n = socket.read(&mut buffer).await.unwrap();
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buffer[..n]);
                if let Some(fim) = dados.windows(4).position(|janela| janela == b"\r\n\r\n") {
                    let cabecalhos = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
                    let tamanho = cabecalhos
                        .lines()
                        .find_map(|linha| {
                            let (nome, valor) = linha.split_once(':')?;
                            nome.trim()
                                .eq_ignore_ascii_case("content-length")
                                .then(|| valor.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    while dados.len() < fim + 4 + tamanho {
                        let n = socket.read(&mut buffer).await.unwrap();
                        if n == 0 {
                            break;
                        }
                        dados.extend_from_slice(&buffer[..n]);
                    }
                    break;
                }
            }
            let texto = String::from_utf8_lossy(&dados).to_string();
            let corpo = texto
                .split_once("\r\n\r\n")
                .map(|(_, corpo)| corpo)
                .unwrap_or("");
            let recebido: Value = serde_json::from_str(corpo).unwrap();
            assert_eq!(recebido, corpo_esperado);
            let resposta = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                json!({ "delivered_to": entregues }).to_string().len(),
                json!({ "delivered_to": entregues })
            );
            socket.write_all(resposta.as_bytes()).await.unwrap();
            texto
        });
        (format!("http://{endereco}/internal/v1/control"), handle)
    }

    #[test]
    fn config_le_mapa_e_redige_token() {
        let config = ConfigControle::de_texto(
            "1:1=http://127.0.0.1:7101/internal/v1/control",
            "segredo-de-teste",
        )
        .unwrap();
        assert_eq!(
            config.destino(1, 1),
            Some("http://127.0.0.1:7101/internal/v1/control")
        );
        assert!(!format!("{config:?}").contains("segredo-de-teste"));
        assert_eq!(
            ConfigControle::de_texto("1:1=https://127.0.0.1/x", "").unwrap_err(),
            ErroConfigControle::TokenAusente
        );
    }

    #[test]
    fn config_recusa_entrada_fora_do_contrato() {
        for urls in [
            "1:1",
            "10:1=http://127.0.0.1/x",
            "1:0=http://127.0.0.1/x",
            "1:1=ftp://127.0.0.1/x",
            "1:1=http://usuario:senha@127.0.0.1/x",
            "1:1=http://127.0.0.1/x,1:1=http://127.0.0.1/y",
        ] {
            assert_eq!(
                ConfigControle::de_texto(urls, "segredo").unwrap_err(),
                ErroConfigControle::Entrada,
                "{urls}"
            );
        }
    }

    #[tokio::test]
    async fn kick_envia_corpo_e_le_ack() {
        let (url, servidor) = servidor_fake(1, json!({ "action": "kick", "session_id": 88 })).await;
        let config = ConfigControle::de_texto(&format!("1:2={url}"), "segredo-de-teste").unwrap();
        let cliente = ClienteControle::novo(config).unwrap();
        assert_eq!(cliente.kick(1, 2, 88).await, Ok(1));
        let texto = servidor.await.unwrap();
        let minusculo = texto.to_ascii_lowercase();
        assert!(minusculo.contains("authorization: bearer segredo-de-teste"));
        assert!(texto.contains("POST /internal/v1/control HTTP/1.1"));
    }

    #[tokio::test]
    async fn broadcast_all_soma_processos() {
        let (url1, servidor1) = servidor_fake(
            2,
            json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
        )
        .await;
        let (url2, servidor2) = servidor_fake(
            3,
            json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
        )
        .await;
        let config =
            ConfigControle::de_texto(&format!("1:1={url1},1:2={url2}"), "segredo-de-teste")
                .unwrap();
        let cliente = ClienteControle::novo(config).unwrap();
        assert_eq!(
            cliente.broadcast(EscopoBroadcast::Todos, "reinício").await,
            Ok(5)
        );
        servidor1.await.unwrap();
        servidor2.await.unwrap();
    }
}
