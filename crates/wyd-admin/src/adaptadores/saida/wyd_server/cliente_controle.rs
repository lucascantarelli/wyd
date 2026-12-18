//! Cliente HTTP do `wyd-server` para kick e broadcast.

use super::configuracao::{ConfigControle, ErroConfigControle, PRAZO_CONTROLE};
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::controle::transmissao::EscopoBroadcast;
use crate::dominio::controle::ErroTransporteControle;
use async_trait::async_trait;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt;
use tokio::task::JoinSet;
use tokio::time::timeout;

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
    ///
    /// Com destinos, exige o material TLS (CA raiz e identidade de cliente) e
    /// recusa qualquer URL que não seja `https://`; sem ele o boot falha.
    pub fn novo(config: ConfigControle) -> Result<Self, ErroConfigControle> {
        let http = if config.destinos.is_empty() {
            None
        } else {
            let tls = config.tls.as_ref().ok_or(ErroConfigControle::TlsAusente)?;
            let ca = reqwest::Certificate::from_pem(&tls.ca_pem)
                .map_err(|_| ErroConfigControle::TlsInvalido)?;
            let mut identidade_pem = tls.cert_pem.clone();
            identidade_pem.extend_from_slice(&tls.key_pem);
            let identidade = reqwest::Identity::from_pem(&identidade_pem)
                .map_err(|_| ErroConfigControle::TlsInvalido)?;
            Some(
                reqwest::Client::builder()
                    .timeout(PRAZO_CONTROLE)
                    .https_only(true)
                    .add_root_certificate(ca)
                    .identity(identidade)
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
                tls: None,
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
impl ControleRemoto for ClienteControle {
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
