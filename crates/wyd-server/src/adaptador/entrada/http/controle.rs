//! Rota HTTP do controle administrativo (`RF-SRV-004`, `LAC-ADM-03`).
//!
//! `POST /internal/v1/control` recebe `kick`/`broadcast` do `wyd-admin` com
//! `Authorization: Bearer <WYD_SERVER_CONTROL_TOKEN>`. O `200` só devolve
//! `{"delivered_to":1}` depois que o comando entrou na fila local; a auditoria
//! registra ação e trace, nunca o token ou o corpo.

use std::time::Duration;

use crate::adaptador::saida::memoria::controle::MemoriaControle;
use crate::aplicacao::executar_controle::{ExecutarControle, PedidoControle, ResultadoControle};
pub use crate::dominio::controle::{Auditoria, Comando, MAX_CORPO};
use crate::porta::controle::{AuditoriaControle, ErroFilaControle, FilaControle};

use super::saude::Resposta;

/// Estado do endpoint de controle.
#[derive(Debug)]
pub struct Controle {
    token: String,
    max_corpo: usize,
    memoria: MemoriaControle,
}

impl Controle {
    /// Cria com token e teto de corpo.
    pub fn novo(token: impl Into<String>, max_corpo: usize) -> Self {
        Self {
            token: token.into(),
            max_corpo,
            memoria: MemoriaControle::default(),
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
        let resultado =
            ExecutarControle::nova(&self.token, self.max_corpo, &self.memoria, &self.memoria)
                .executar(PedidoControle {
                    autorizacao: req.header("authorization"),
                    papel: req.header("x-wyd-role"),
                    trace: req.header("x-trace-id"),
                    corpo: &req.corpo,
                });
        match resultado {
            ResultadoControle::Aceito { delivered_to } => {
                json(200, &format!("{{\"delivered_to\":{delivered_to}}}"))
            }
            ResultadoControle::CorpoGrande => json(413, "{\"erro\":\"corpo_grande\"}"),
            ResultadoControle::Token => json(401, "{\"erro\":\"token\"}"),
            ResultadoControle::Permissao => json(403, "{\"erro\":\"permissao\"}"),
            ResultadoControle::Corpo => json(400, "{\"erro\":\"corpo\"}"),
            ResultadoControle::Fila => json(503, "{\"erro\":\"fila\"}"),
        }
    }

    /// Comandos ainda não aplicados (o ack não espera a aplicação).
    #[must_use]
    pub fn pendentes(&self) -> usize {
        self.memoria.pendentes()
    }

    /// Drena e devolve os comandos aceitos.
    pub fn drenar(&self) -> Vec<Comando> {
        self.memoria.drenar()
    }

    /// Auditoria acumulada.
    #[must_use]
    pub fn auditoria(&self) -> Vec<Auditoria> {
        self.memoria.listar()
    }
}

impl FilaControle for Controle {
    fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle> {
        FilaControle::enfileirar(&self.memoria, comando)
    }

    fn pendentes(&self) -> usize {
        FilaControle::pendentes(&self.memoria)
    }

    fn drenar(&self) -> Vec<Comando> {
        FilaControle::drenar(&self.memoria)
    }

    fn aguardar(&self, prazo: Duration) -> Vec<Comando> {
        FilaControle::aguardar(&self.memoria, prazo)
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
                    "{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{\"group_id\":1,\"channel\":2}}",
                    "segredo",
                    None
                ))
                .status,
            200
        );
        assert_eq!(
            controle
                .atender(&req(
                    "{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{\"all\":true}}",
                    "segredo",
                    None
                ))
                .status,
            200
        );
        assert_eq!(
            controle
                .atender(&req(
                    "{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{\"group_id\":10,\"channel\":2}}",
                    "segredo",
                    None
                ))
                .status,
            400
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
