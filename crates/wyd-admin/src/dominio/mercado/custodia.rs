//! custodia — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Primeiro slot da mochila; 0–15 é equipamento.
pub const SLOT_MOCHILA_MIN: i64 = 16;
/// Último slot aceito pelo schema (`ck_character_item_slot`).
pub const SLOT_MAX: i64 = 79;
/// Custódia de item (`game.market_escrow`), lida do caminho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdCustodia(i64);

impl IdCustodia {
    /// Aceita só custódia maior que zero.
    #[must_use]
    pub fn novo(id: i64) -> Option<Self> {
        (id > 0).then_some(Self(id))
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(self) -> i64 {
        self.0
    }
}

/// Corpo de `POST /characters/{id}/escrow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoCustodia {
    /// Slot de origem, 0–79.
    pub slot: i64,
    /// Índice que o chamador espera encontrar no slot.
    pub expected_item_index: i64,
    /// Id do anúncio em `portal.market_listing`.
    pub listing_ref: i64,
}

impl CorpoCustodia {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroMercado> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroMercado::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroMercado::CorpoInvalido)?;
        let slot = objeto
            .get("slot")
            .and_then(Value::as_i64)
            .ok_or(ErroMercado::CorpoInvalido)?;
        let expected_item_index = objeto
            .get("expected_item_index")
            .and_then(Value::as_i64)
            .ok_or(ErroMercado::CorpoInvalido)?;
        let listing_ref = objeto
            .get("listing_ref")
            .and_then(Value::as_i64)
            .ok_or(ErroMercado::CorpoInvalido)?;
        Ok(Self {
            slot,
            expected_item_index,
            listing_ref,
        })
    }

    /// Valida o slot e os identificadores antes de tocar no banco.
    pub fn validar(&self) -> Result<(), ErroMercado> {
        if !(0..=SLOT_MAX).contains(&self.slot)
            || self.expected_item_index < 0
            || self.expected_item_index > i32::MAX as i64
            || self.listing_ref <= 0
        {
            return Err(ErroMercado::RegraViolacao);
        }
        Ok(())
    }
}

/// Resposta de `POST /characters/{id}/escrow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaCustodia {
    /// Id da linha criada em `game.market_escrow`.
    pub escrow_id: i64,
    /// Estado da custódia, sempre `retido` na criação.
    pub state: String,
    /// Personagem de origem.
    pub character_id: i64,
    /// Índice do item custodiado.
    pub item_index: i64,
    /// Quantidade custodiada.
    pub qty: i64,
    /// Refino do item.
    pub refine: i64,
    /// Marca de item ancient.
    pub ancient: bool,
    /// Efeito de gema.
    pub gem_effect: i64,
    /// Valor da gema.
    pub gem_value: i64,
    /// Id da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaCustodia {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "escrow_id": self.escrow_id,
            "state": self.state,
            "character_id": self.character_id,
            "item_index": self.item_index,
            "qty": self.qty,
            "refine": self.refine,
            "ancient": self.ancient,
            "gem_effect": self.gem_effect,
            "gem_value": self.gem_value,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
