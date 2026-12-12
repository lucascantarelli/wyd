//! entrega — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Motivo de devolução por fim de leilão.
pub const MOTIVO_EXPIRADO: &str = "expirado";
/// Motivo de devolução por disputa favorável ao vendedor.
pub const MOTIVO_DISPUTA_VENDEDOR: &str = "disputa_vendedor";

/// Corpo de `POST /escrows/{id}/deliver`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoEntrega {
    /// Personagem do comprador.
    pub character_id: i64,
    /// Estado que o chamador espera encontrar na custódia.
    pub expected_state: String,
}

impl CorpoEntrega {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroMercado> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroMercado::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroMercado::CorpoInvalido)?;
        let character_id = objeto
            .get("character_id")
            .and_then(Value::as_i64)
            .ok_or(ErroMercado::CorpoInvalido)?;
        let expected_state = objeto
            .get("expected_state")
            .and_then(Value::as_str)
            .ok_or(ErroMercado::CorpoInvalido)?
            .to_string();
        Ok(Self {
            character_id,
            expected_state,
        })
    }

    /// Valida o personagem e o estado esperado.
    pub fn validar(&self) -> Result<(), ErroMercado> {
        if self.character_id <= 0 {
            return Err(ErroMercado::RegraViolacao);
        }
        if !estado_valido(&self.expected_state) {
            return Err(ErroMercado::RegraViolacao);
        }
        Ok(())
    }
}

/// Corpo de `POST /escrows/{id}/return`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoDevolucao {
    /// Estado que o chamador espera encontrar na custódia.
    pub expected_state: String,
    /// `expirado` ou `disputa_vendedor`.
    pub reason: String,
}

impl CorpoDevolucao {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroMercado> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroMercado::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroMercado::CorpoInvalido)?;
        let expected_state = objeto
            .get("expected_state")
            .and_then(Value::as_str)
            .ok_or(ErroMercado::CorpoInvalido)?
            .to_string();
        let reason = objeto
            .get("reason")
            .and_then(Value::as_str)
            .ok_or(ErroMercado::CorpoInvalido)?
            .to_string();
        Ok(Self {
            expected_state,
            reason,
        })
    }

    /// Valida o estado e o motivo fechado da devolução.
    pub fn validar(&self) -> Result<(), ErroMercado> {
        if !estado_valido(&self.expected_state) || !motivo_valido(&self.reason) {
            return Err(ErroMercado::RegraViolacao);
        }
        Ok(())
    }
}

/// Corpo de `POST /escrows/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoCancelamento {
    /// Estado que o chamador espera encontrar na custódia.
    pub expected_state: String,
}

impl CorpoCancelamento {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroMercado> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroMercado::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroMercado::CorpoInvalido)?;
        let expected_state = objeto
            .get("expected_state")
            .and_then(Value::as_str)
            .ok_or(ErroMercado::CorpoInvalido)?
            .to_string();
        Ok(Self { expected_state })
    }

    /// Valida o estado esperado.
    pub fn validar(&self) -> Result<(), ErroMercado> {
        if !estado_valido(&self.expected_state) {
            return Err(ErroMercado::RegraViolacao);
        }
        Ok(())
    }
}

/// Resposta de entrega, devolução e cancelamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaMovimento {
    /// Id da custódia movimentada.
    pub escrow_id: i64,
    /// Estado final da custódia.
    pub state: String,
    /// Slot de destino do item.
    pub slot: i64,
    /// Id da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaMovimento {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "escrow_id": self.escrow_id,
            "state": self.state,
            "slot": self.slot,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}

fn estado_valido(estado: &str) -> bool {
    matches!(estado, "retido" | "entregue" | "devolvido")
}

fn motivo_valido(motivo: &str) -> bool {
    matches!(motivo, MOTIVO_EXPIRADO | MOTIVO_DISPUTA_VENDEDOR)
}
