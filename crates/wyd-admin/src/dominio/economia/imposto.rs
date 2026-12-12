//! Alíquota de imposto: faixa 0–10000 bps e corpo da ação (`ADM-07`).
//!
//! Regra pura: sem I/O.

use super::*;
use serde_json::{json, Value};

/// Menor alíquota aceita por `ck_city_imposto` (`0011`).
pub const TAX_RATE_BPS_MIN: i64 = 0;

/// Maior alíquota aceita por `ck_city_imposto` (`0011`).
pub const TAX_RATE_BPS_MAX: i64 = 10_000;

/// Código da cidade lido do caminho do imposto.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CodigoCidade(String);

impl CodigoCidade {
    /// Aceita código não vazio, sem `/`.
    #[must_use]
    pub fn novo(code: &str) -> Option<Self> {
        (!code.is_empty() && !code.contains('/')).then(|| Self(code.to_string()))
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(&self) -> &str {
        &self.0
    }
}

/// Corpo de `PUT /cities/{code}/tax`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpoImposto {
    /// Alíquota em basis points, 0–10.000.
    pub tax_rate_bps: i64,
    /// Alíquota esperada antes da ação (conferência otimista).
    pub expected_tax_rate_bps: i64,
}

impl CorpoImposto {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroEconomia> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroEconomia::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroEconomia::CorpoInvalido)?;
        let tax_rate_bps = objeto
            .get("tax_rate_bps")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        let expected_tax_rate_bps = objeto
            .get("expected_tax_rate_bps")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        Ok(Self {
            tax_rate_bps,
            expected_tax_rate_bps,
        })
    }

    /// Valida a faixa da alíquota antes de qualquer toque no banco.
    pub fn validar(&self) -> Result<(), ErroEconomia> {
        if (TAX_RATE_BPS_MIN..=TAX_RATE_BPS_MAX).contains(&self.tax_rate_bps) {
            Ok(())
        } else {
            Err(ErroEconomia::RegraViolacao)
        }
    }
}

/// Estado da cidade devolvido no `200` do imposto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaImposto {
    /// Código da cidade.
    pub code: String,
    /// Alíquota gravada.
    pub tax_rate_bps: i32,
    /// Instante do trigger `trg_city_set_updated_at`, em UTC.
    pub updated_at: String,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaImposto {
    /// Serializa o estado gravado, sem PII e sem campo interno.
    pub fn para_json(&self) -> String {
        json!({
            "code": self.code,
            "tax_rate_bps": self.tax_rate_bps,
            "updated_at": self.updated_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
