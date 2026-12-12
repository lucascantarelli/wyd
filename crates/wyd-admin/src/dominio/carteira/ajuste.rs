//! ajuste — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Corpo de `POST /accounts/{id}/wallet-adjustments`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoAjuste {
    /// Variação do saldo; não pode ser zero.
    pub delta: i64,
    /// Motivo do lançamento, 1–64 caracteres.
    pub reason: String,
    /// Saldo esperado antes da ação (conferência otimista).
    pub expected_coin: i64,
}

impl CorpoAjuste {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroCarteira> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroCarteira::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroCarteira::CorpoInvalido)?;
        let delta = objeto
            .get("delta")
            .and_then(Value::as_i64)
            .ok_or(ErroCarteira::CorpoInvalido)?;
        let reason = objeto
            .get("reason")
            .and_then(Value::as_str)
            .ok_or(ErroCarteira::CorpoInvalido)?
            .to_string();
        let expected_coin = objeto
            .get("expected_coin")
            .and_then(Value::as_i64)
            .ok_or(ErroCarteira::CorpoInvalido)?;
        Ok(Self {
            delta,
            reason,
            expected_coin,
        })
    }

    /// Valida as regras do contrato antes de qualquer toque no banco.
    pub fn validar(&self) -> Result<(), ErroCarteira> {
        if self.delta == 0 {
            return Err(ErroCarteira::RegraViolacao);
        }
        let tamanho = self.reason.chars().count();
        if !(1..=MOTIVO_MAX).contains(&tamanho) || self.reason.trim().is_empty() {
            return Err(ErroCarteira::RegraViolacao);
        }
        Ok(())
    }
}

/// Resposta `200` do ajuste de carteira.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaAjuste {
    /// Conta ajustada.
    pub account_id: i64,
    /// Saldo resultante.
    pub coin: i64,
    /// Identificador da linha em `game.account_ledger`.
    pub ledger_id: i64,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaAjuste {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "account_id": self.account_id,
            "coin": self.coin,
            "ledger_id": self.ledger_id,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
