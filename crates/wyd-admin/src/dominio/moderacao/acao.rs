//! acao — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Tamanho máximo do `reason`, em caracteres.
pub const MOTIVO_MAX: usize = 500;

/// Corpo de `POST /accounts/{id}/moderation`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoModeracao {
    /// Novo estado de bloqueio.
    pub blocked: bool,
    /// Motivo; obrigatório e não vazio quando `blocked = true`.
    pub reason: Option<String>,
    /// Estado esperado antes da ação (conferência otimista).
    pub expected_blocked: bool,
}

impl CorpoModeracao {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroModeracao> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroModeracao::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroModeracao::CorpoInvalido)?;
        let blocked = objeto
            .get("blocked")
            .and_then(Value::as_bool)
            .ok_or(ErroModeracao::CorpoInvalido)?;
        let expected_blocked = objeto
            .get("expected_blocked")
            .and_then(Value::as_bool)
            .ok_or(ErroModeracao::CorpoInvalido)?;
        let reason = match objeto.get("reason") {
            None | Some(Value::Null) => None,
            Some(Value::String(texto)) => Some(texto.clone()),
            Some(_) => return Err(ErroModeracao::CorpoInvalido),
        };
        Ok(Self {
            blocked,
            reason,
            expected_blocked,
        })
    }

    /// Valida a regra do motivo: obrigatório e não vazio ao bloquear.
    pub fn validar(&self) -> Result<(), ErroModeracao> {
        if self.blocked && !self.motivo_valido() {
            return Err(ErroModeracao::MotivoInvalido);
        }
        Ok(())
    }

    /// Verdadeiro quando o motivo atende a 1–500 caracteres.
    fn motivo_valido(&self) -> bool {
        self.reason
            .as_deref()
            .map(|motivo| {
                let n = motivo.chars().count();
                (1..=MOTIVO_MAX).contains(&n) && !motivo.trim().is_empty()
            })
            .unwrap_or(false)
    }
}
/// Resposta `200` da moderação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaModeracao {
    /// Conta moderada.
    pub account_id: i64,
    /// Estado resultante.
    pub blocked: bool,
    /// Instante do bloqueio, ou `null` ao desbloquear.
    pub blocked_at: Option<String>,
    /// Identificador da auditoria.
    pub audit_id: u64,
}

impl RespostaModeracao {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "account_id": self.account_id,
            "blocked": self.blocked,
            "blocked_at": self.blocked_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
