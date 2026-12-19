//! Resposta HTTP: estado, corpo JSON, cabeçalhos e envelope de erro.

use crate::dominio::erro::ErroDominio;

/// Resposta HTTP mínima: estado, corpo JSON e cabeçalhos extras.
#[derive(Debug, PartialEq, Eq)]
pub struct Resposta {
    /// Status HTTP numérico.
    pub status: u16,
    /// Corpo JSON da resposta.
    pub corpo: String,
    /// Cabeçalhos adicionais (`Retry-After`, `Idempotency-Replayed`, …).
    pub cabecalhos: Vec<(String, String)>,
}

pub(super) fn resposta_health() -> Resposta {
    Resposta::nova(200, CORPO_HEALTH)
}

impl Resposta {
    /// Cria uma resposta sem cabeçalhos extras.
    pub fn nova(status: u16, corpo: impl Into<String>) -> Self {
        Self {
            status,
            corpo: corpo.into(),
            cabecalhos: Vec::new(),
        }
    }

    /// Acrescenta um cabeçalho à resposta.
    pub fn com_cabecalho(mut self, nome: impl Into<String>, valor: impl Into<String>) -> Self {
        self.cabecalhos.push((nome.into(), valor.into()));
        self
    }

    /// Indica se a resposta veio do corpo gravado de uma chave idempotente.
    pub fn repetida(&self) -> bool {
        self.cabecalhos.iter().any(|(nome, valor)| {
            nome.eq_ignore_ascii_case("Idempotency-Replayed") && valor == "true"
        })
    }

    fn razao(&self) -> &'static str {
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            408 => "Request Timeout",
            409 => "Conflict",
            413 => "Payload Too Large",
            422 => "Unprocessable Entity",
            428 => "Precondition Required",
            500 => "Internal Server Error",
            503 => "Service Unavailable",
            504 => "Gateway Timeout",
            _ => "Internal Server Error",
        }
    }

    /// Serializa a resposta HTTP/1.1 com `Connection: close`.
    pub fn para_wire(&self) -> String {
        let mut saida = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n",
            self.status,
            self.razao(),
            self.corpo.len()
        );
        for (nome, valor) in &self.cabecalhos {
            saida.push_str(&format!("{nome}: {valor}\r\n"));
        }
        saida.push_str("Connection: close\r\n\r\n");
        saida.push_str(&self.corpo);
        saida
    }
}

/// Corpo único de `/health`, na forma do contrato C4.
const CORPO_HEALTH: &str = r#"{"status":"ok"}"#;

/// Erro no envelope do contrato C4 (`error.code` + `error.trace_id`).
/// Escreve o envelope de erro de qualquer erro do contrato.
pub(super) fn erro_contrato(erro: &impl ErroDominio, trace: &str) -> Resposta {
    erro_json(erro.status(), erro.codigo(), trace)
}

pub(super) fn erro_json(status: u16, codigo: &str, trace: &str) -> Resposta {
    let corpo = serde_json::json!({
        "error": { "code": codigo, "trace_id": trace }
    })
    .to_string();
    Resposta::nova(status, corpo)
}
