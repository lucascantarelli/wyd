//! Controle administrativo do processo (`RF-SRV-004`, `LAC-ADM-03`).
//!
//! `POST /internal/v1/control` recebe `kick`/`broadcast` do `wyd-admin` com
//! `Authorization: Bearer <WYD_SERVER_CONTROL_TOKEN>`. O `200` só devolve
//! `{"delivered_to":1}` depois que o comando entrou na fila local; a auditoria
//! registra ação e trace, nunca o token ou o corpo.
//!
//! O endpoint usa o mesmo listener das sondas (`7101`/`7102` no Compose), porque
//! `WYD_SERVER_CONTROL_URLS` aponta para esse endereço. Sem token configurado o
//! processo responde `401` e não executa nada.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::health::Resposta;

/// Maior corpo JSON aceito pelo controle.
pub const MAX_CORPO: usize = 8 * 1024;

/// Comando aceito e ainda não aplicado ao canal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    /// Encerrar uma sessão.
    Kick {
        /// Sessão alvo.
        session_id: u64,
    },
    /// Publicar mensagem em um escopo.
    Broadcast {
        /// Texto da mensagem.
        message: String,
        /// Escopo recebido (`all`, `group_id:channel` ou `channel`).
        escopo: String,
    },
}

/// Registro de auditoria em memória do processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auditoria {
    /// Ação aceita.
    pub acao: String,
    /// Trace do chamador, quando presente.
    pub trace: Option<String>,
    /// Destinos entregues (sempre 1 neste processo).
    pub delivered_to: u32,
}

/// Estado do endpoint de controle.
#[derive(Debug)]
pub struct Controle {
    token: String,
    max_corpo: usize,
    pendentes: Mutex<VecDeque<Comando>>,
    auditoria: Mutex<Vec<Auditoria>>,
}

impl Controle {
    /// Cria com token e teto de corpo.
    pub fn novo(token: impl Into<String>, max_corpo: usize) -> Self {
        Self {
            token: token.into(),
            max_corpo,
            pendentes: Mutex::new(VecDeque::new()),
            auditoria: Mutex::new(Vec::new()),
        }
    }

    /// Lê `WYD_SERVER_CONTROL_TOKEN`; vazio significa endpoint fechado.
    #[must_use]
    pub fn do_ambiente() -> Self {
        Self::novo(
            std::env::var("WYD_SERVER_CONTROL_TOKEN").unwrap_or_default(),
            MAX_CORPO,
        )
    }

    /// Controle sem token: toda chamada recebe `401`.
    #[must_use]
    pub fn desabilitado() -> Self {
        Self::novo(String::new(), MAX_CORPO)
    }

    /// Há token configurado.
    #[must_use]
    pub fn habilitado(&self) -> bool {
        !self.token.is_empty()
    }

    /// Atende uma requisição HTTP bruta.
    #[must_use]
    pub fn atender(&self, bruto: &str) -> Resposta {
        let Ok(req) = Requisicao::parse(bruto) else {
            return json(400, "{\"erro\":\"requisicao\"}");
        };
        if req.caminho != "/internal/v1/control" {
            return json(404, "{\"erro\":\"rota\"}");
        }
        if req.metodo != "POST" {
            return json(405, "{\"erro\":\"metodo\"}");
        }
        if req.corpo.len() > self.max_corpo {
            return json(413, "{\"erro\":\"corpo_grande\"}");
        }
        let Some(autorizacao) = req.header("authorization") else {
            return json(401, "{\"erro\":\"token\"}");
        };
        let Some(token) = autorizacao.strip_prefix("Bearer ") else {
            return json(401, "{\"erro\":\"token\"}");
        };
        if !self.habilitado() || !iguais(token.trim(), &self.token) {
            return json(401, "{\"erro\":\"token\"}");
        }
        if req
            .header("x-wyd-role")
            .is_some_and(|papel| papel.eq_ignore_ascii_case("member"))
        {
            return json(403, "{\"erro\":\"permissao\"}");
        }
        let Ok(comando) = Comando::do_json(&req.corpo) else {
            return json(400, "{\"erro\":\"corpo\"}");
        };
        let acao = match &comando {
            Comando::Kick { .. } => "kick",
            Comando::Broadcast { .. } => "broadcast",
        };
        if let Ok(mut pendentes) = self.pendentes.lock() {
            pendentes.push_back(comando);
        } else {
            return json(503, "{\"erro\":\"fila\"}");
        }
        if let Ok(mut auditoria) = self.auditoria.lock() {
            auditoria.push(Auditoria {
                acao: acao.to_string(),
                trace: req.header("x-trace-id").map(str::to_string),
                delivered_to: 1,
            });
        }
        json(200, "{\"delivered_to\":1}")
    }

    /// Comandos ainda não aplicados (o ack não espera a aplicação).
    #[must_use]
    pub fn pendentes(&self) -> usize {
        self.pendentes.lock().map(|fila| fila.len()).unwrap_or(0)
    }

    /// Drena e devolve os comandos aceitos.
    pub fn drenar(&self) -> Vec<Comando> {
        self.pendentes
            .lock()
            .map(|mut fila| fila.drain(..).collect())
            .unwrap_or_default()
    }

    /// Auditoria acumulada.
    #[must_use]
    pub fn auditoria(&self) -> Vec<Auditoria> {
        self.auditoria
            .lock()
            .map(|registros| registros.clone())
            .unwrap_or_default()
    }
}

impl Comando {
    fn do_json(corpo: &str) -> Result<Self, ()> {
        let acao = campo(corpo, "action").ok_or(())?;
        match acao.as_str() {
            "kick" => {
                let session_id = campo(corpo, "session_id")
                    .ok_or(())?
                    .parse::<u64>()
                    .map_err(|_| ())?;
                if session_id == 0 {
                    return Err(());
                }
                Ok(Self::Kick { session_id })
            }
            "broadcast" => {
                let message = campo(corpo, "message").ok_or(())?;
                if message.is_empty() {
                    return Err(());
                }
                let escopo = campo(corpo, "scope").unwrap_or_else(|| String::from("all"));
                Ok(Self::Broadcast { message, escopo })
            }
            _ => Err(()),
        }
    }
}

struct Requisicao {
    metodo: String,
    caminho: String,
    headers: Vec<(String, String)>,
    corpo: String,
}

impl Requisicao {
    fn parse(bruto: &str) -> Result<Self, ()> {
        let (cabecalhos, corpo) = bruto.split_once("\r\n\r\n").ok_or(())?;
        let mut linhas = cabecalhos.lines();
        let primeira = linhas.next().ok_or(())?;
        let mut partes = primeira.split_whitespace();
        let metodo = partes.next().ok_or(())?.to_string();
        let caminho = partes.next().ok_or(())?.to_string();
        let mut headers = Vec::new();
        for linha in linhas {
            let (nome, valor) = linha.split_once(':').ok_or(())?;
            headers.push((nome.trim().to_ascii_lowercase(), valor.trim().to_string()));
        }
        let tamanho = headers
            .iter()
            .find(|(nome, _)| nome == "content-length")
            .and_then(|(_, valor)| valor.parse::<usize>().ok())
            .unwrap_or(0);
        if corpo.len() < tamanho {
            return Err(());
        }
        Ok(Self {
            metodo,
            caminho,
            headers,
            corpo: corpo[..tamanho].to_string(),
        })
    }

    fn header(&self, nome: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(chave, _)| chave == nome)
            .map(|(_, valor)| valor.as_str())
    }
}

fn campo(corpo: &str, nome: &str) -> Option<String> {
    let chave = format!("\"{nome}\"");
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    if let Some(resto) = resto.strip_prefix('"') {
        let fim = resto.find('"')?;
        return Some(resto[..fim].to_string());
    }
    let fim = resto
        .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
        .unwrap_or(resto.len());
    Some(resto[..fim].to_string())
}

fn iguais(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

fn json(status: u16, corpo: &str) -> Resposta {
    Resposta {
        status,
        corpo: corpo.to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn req(corpo: &str, token: &str, papel: Option<&str>) -> String {
        let papel = papel
            .map(|p| format!("X-WYD-Role: {p}\r\n"))
            .unwrap_or_default();
        format!(
            "POST /internal/v1/control HTTP/1.1\r\nAuthorization: Bearer {token}\r\nX-Trace-Id: t1\r\n{papel}Content-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        )
    }

    #[test]
    fn sem_token_e_401_e_nao_enfileira() {
        let controle = Controle::novo("segredo", MAX_CORPO);
        let resposta = controle.atender(&req("{\"action\":\"kick\",\"session_id\":1}", "", None));
        assert_eq!(resposta.status, 401);
        assert_eq!(controle.pendentes(), 0);
        assert!(controle.auditoria().is_empty());
    }

    #[test]
    fn papel_member_e_403() {
        let controle = Controle::novo("segredo", MAX_CORPO);
        let resposta = controle.atender(&req(
            "{\"action\":\"kick\",\"session_id\":1}",
            "segredo",
            Some("member"),
        ));
        assert_eq!(resposta.status, 403);
        assert_eq!(controle.pendentes(), 0);
    }

    #[test]
    fn ack_vem_antes_da_aplicacao_e_auditoria_registra() {
        let controle = Controle::novo("segredo", MAX_CORPO);
        let resposta = controle.atender(&req(
            "{\"action\":\"kick\",\"session_id\":88}",
            "segredo",
            None,
        ));
        assert_eq!(resposta.status, 200);
        assert_eq!(resposta.corpo, "{\"delivered_to\":1}");
        assert_eq!(controle.pendentes(), 1);
        let auditoria = controle.auditoria();
        assert_eq!(auditoria[0].acao, "kick");
        assert_eq!(auditoria[0].trace.as_deref(), Some("t1"));
        assert_eq!(controle.drenar(), vec![Comando::Kick { session_id: 88 }]);
    }

    #[test]
    fn broadcast_e_corpo_invalido() {
        let controle = Controle::novo("segredo", MAX_CORPO);
        assert_eq!(
            controle
                .atender(&req(
                    "{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":\"1:2\"}",
                    "segredo",
                    None
                ))
                .status,
            200
        );
        assert_eq!(
            controle
                .atender(&req("{\"action\":\"nada\"}", "segredo", None))
                .status,
            400
        );
        assert_eq!(
            controle
                .atender("POST /internal/v1/control HTTP/1.1\r\n\r\n")
                .status,
            401
        );
    }

    #[test]
    fn token_errado_e_rota_ou_metodo_errado() {
        let controle = Controle::novo("segredo", MAX_CORPO);
        assert_eq!(
            controle
                .atender(&req(
                    "{\"action\":\"kick\",\"session_id\":1}",
                    "outro",
                    None
                ))
                .status,
            401
        );
        assert_eq!(
            controle
                .atender("GET /internal/v1/control HTTP/1.1\r\n\r\n")
                .status,
            405
        );
        assert_eq!(controle.atender("POST /x HTTP/1.1\r\n\r\n").status, 404);
    }
}
