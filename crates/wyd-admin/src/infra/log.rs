//! Log estruturado das ações do contrato C4 (ADM-09, RNF-ADM-004/005).
//!
//! O log de uma ação é um único objeto JSON por linha, com `trace_id`, ação
//! fechada, rota-modelo, resultado, status e `audit_id`. O tipo [`Evento`] não
//! aceita corpo, nota, mensagem, token nem cabeçalho: texto livre e PII não têm
//! caminho para o log. `audit_id` é extraído do JSON de resposta já produzido,
//! não do corpo bruto da requisição.

use serde_json::{json, Value};

/// Nome do processo no campo `service`.
pub const SERVICO: &str = "wyd-admin";

/// Resultado observável de uma ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    /// Executou e devolveu `200`.
    Sucesso,
    /// Devolveu o corpo gravado de uma chave idempotente.
    Replay,
    /// Terminou com erro (`4xx`/`5xx`).
    Erro,
}

impl Resultado {
    /// Rótulo estável do campo `outcome`.
    pub fn como_str(self) -> &'static str {
        match self {
            Resultado::Sucesso => "success",
            Resultado::Replay => "replay",
            Resultado::Erro => "error",
        }
    }
}

/// Evento de uma ação reconhecida pelo `wyd-admin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    /// `X-Trace-Id` da requisição (pode ser vazio quando a autenticação falha).
    pub trace_id: String,
    /// Ação fechada de `ops.audit_log`, quando a rota escreve.
    pub acao: &'static str,
    /// Rota-modelo do contrato C4.
    pub rota: &'static str,
    /// Resultado observável.
    pub resultado: Resultado,
    /// Status HTTP devolvido.
    pub status: u16,
    /// `audit_id` devolvido pela ação, quando houver.
    pub audit_id: Option<i64>,
}

impl Evento {
    /// Monta o evento a partir da resposta, sem receber o corpo da requisição.
    pub fn da_resposta(
        trace_id: &str,
        acao: &'static str,
        rota: &'static str,
        resposta: &crate::adaptadores::entrada::http::resposta::Resposta,
    ) -> Self {
        let resultado = if resposta.repetida() {
            Resultado::Replay
        } else if resposta.status == 200 {
            Resultado::Sucesso
        } else {
            Resultado::Erro
        };
        Self {
            trace_id: trace_id.to_string(),
            acao,
            rota,
            resultado,
            status: resposta.status,
            audit_id: audit_id_da_resposta(&resposta.corpo),
        }
    }

    /// Serializa o evento como uma linha JSON, com chaves fixas.
    pub fn para_linha(&self) -> String {
        json!({
            "event": "admin.action",
            "service": SERVICO,
            "trace_id": self.trace_id,
            "action": self.acao,
            "route": self.rota,
            "outcome": self.resultado.como_str(),
            "status": self.status,
            "audit_id": self.audit_id,
        })
        .to_string()
    }

    /// Emite o evento no `stdout`, uma linha por ação.
    pub fn emitir(&self) {
        println!("{}", self.para_linha());
    }
}

/// Extrai `audit_id` de um corpo de resposta sem guardar o corpo.
///
/// O campo é procurado no JSON já serializado pela ação; a resposta de erro não
/// tem `audit_id` e devolve `None`.
pub fn audit_id_da_resposta(corpo: &str) -> Option<i64> {
    let valor: Value = serde_json::from_str(corpo).ok()?;
    let audit_id = valor.get("audit_id")?;
    audit_id
        .as_i64()
        .or_else(|| i64::try_from(audit_id.as_u64()?).ok())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(status: u16, corpo: &str) -> crate::adaptadores::entrada::http::resposta::Resposta {
        crate::adaptadores::entrada::http::resposta::Resposta::nova(status, corpo)
    }

    #[test]
    fn sucesso_extrai_audit_id_e_serializa_chaves_fixas() {
        let evento = Evento::da_resposta(
            "trace-1",
            "admin.session.kick",
            "/sessions/{id}/kick",
            &resposta(200, r#"{"session_id":88,"audit_id":9003}"#),
        );
        let linha: Value = serde_json::from_str(&evento.para_linha()).unwrap();
        assert_eq!(linha["event"], "admin.action");
        assert_eq!(linha["service"], "wyd-admin");
        assert_eq!(linha["trace_id"], "trace-1");
        assert_eq!(linha["action"], "admin.session.kick");
        assert_eq!(linha["route"], "/sessions/{id}/kick");
        assert_eq!(linha["outcome"], "success");
        assert_eq!(linha["status"], 200);
        assert_eq!(linha["audit_id"], 9003);
        let chaves: Vec<&str> = linha
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            chaves,
            ["action", "audit_id", "event", "outcome", "route", "service", "status", "trace_id"]
        );
    }

    #[test]
    fn replay_e_erro_sao_classificados_sem_audit_id() {
        let replay =
            resposta(200, r#"{"audit_id":7}"#).com_cabecalho("Idempotency-Replayed", "true");
        let evento = Evento::da_resposta("trace-2", "admin.broadcast", "/broadcasts", &replay);
        assert_eq!(evento.resultado, Resultado::Replay);
        assert_eq!(evento.audit_id, Some(7));

        let erro = Evento::da_resposta(
            "",
            "admin.account.moderate",
            "/accounts/{id}/moderation",
            &resposta(409, r#"{"error":{"code":"ADM_STATE_MISMATCH"}}"#),
        );
        assert_eq!(erro.resultado, Resultado::Erro);
        assert_eq!(erro.audit_id, None);
    }

    #[test]
    fn resposta_sem_json_nao_quebra_e_nao_extrai_audit_id() {
        assert_eq!(audit_id_da_resposta("texto"), None);
        assert_eq!(audit_id_da_resposta(r#"{"audit_id":"9"}"#), None);
        assert_eq!(audit_id_da_resposta(r#"{"audit_id":9}"#), Some(9));
    }
}
