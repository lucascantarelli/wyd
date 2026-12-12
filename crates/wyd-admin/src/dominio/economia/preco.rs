//! Preço de item por NPC (`ADM-07`).
//!
//! Regra pura: sem I/O.

use super::*;
use serde_json::{json, Value};

/// Índice de item lido do caminho do preço.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IndiceItem(i32);

impl IndiceItem {
    /// Aceita o índice que cabe na coluna `INTEGER`.
    #[must_use]
    pub fn novo(indice: i64) -> Option<Self> {
        i32::try_from(indice).ok().map(Self)
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(self) -> i32 {
        self.0
    }
}

/// NPC que pratica o preço, lido do caminho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdNpc(i32);

impl IdNpc {
    /// Aceita o NPC que cabe na coluna `INTEGER`.
    #[must_use]
    pub fn novo(id: i64) -> Option<Self> {
        i32::try_from(id).ok().map(Self)
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(self) -> i32 {
        self.0
    }
}

/// Corpo de `PUT /items/{item_index}/prices/{npc_id}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpoPreco {
    /// Preço de compra, não negativo.
    pub buy_price: i64,
    /// Preço de venda, não negativo.
    pub sell_price: i64,
    /// Preço de compra esperado (conferência otimista).
    pub expected_buy_price: i64,
    /// Preço de venda esperado (conferência otimista).
    pub expected_sell_price: i64,
}

impl CorpoPreco {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroEconomia> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroEconomia::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroEconomia::CorpoInvalido)?;
        let buy_price = objeto
            .get("buy_price")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        let sell_price = objeto
            .get("sell_price")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        let expected_buy_price = objeto
            .get("expected_buy_price")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        let expected_sell_price = objeto
            .get("expected_sell_price")
            .and_then(Value::as_i64)
            .ok_or(ErroEconomia::CorpoInvalido)?;
        Ok(Self {
            buy_price,
            sell_price,
            expected_buy_price,
            expected_sell_price,
        })
    }

    /// Valida os dois preços novos antes de qualquer toque no banco.
    pub fn validar(&self) -> Result<(), ErroEconomia> {
        if self.buy_price < 0 || self.sell_price < 0 {
            return Err(ErroEconomia::RegraViolacao);
        }
        Ok(())
    }
}

/// Estado do par de preço devolvido no `200`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaPreco {
    /// Índice do item.
    pub item_index: i32,
    /// NPC que pratica o preço.
    pub npc_id: i32,
    /// Preço de compra gravado.
    pub buy_price: i64,
    /// Preço de venda gravado.
    pub sell_price: i64,
    /// Instante do trigger `trg_item_price_set_updated_at`, em UTC.
    pub updated_at: String,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaPreco {
    /// Serializa o estado gravado, sem PII e sem campo interno.
    pub fn para_json(&self) -> String {
        json!({
            "item_index": self.item_index,
            "npc_id": self.npc_id,
            "buy_price": self.buy_price,
            "sell_price": self.sell_price,
            "updated_at": self.updated_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
