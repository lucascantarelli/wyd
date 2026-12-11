//! Imposto de cidade e preço de item — `PUT /cities/{code}/tax` e
//! `PUT /items/{item_index}/prices/{npc_id}` (RF-ADM-006/007, C4 §4.6/§4.7).
//!
//! A forma pura das duas ações vive aqui: leitura do corpo, faixa da alíquota,
//! preços não negativos e o estado devolvido no `200`. A escrita real —
//! `UPDATE` em `game.city`/`game.item_price` e `ops.audit_log` — fica em
//! [`crate::banco`], porque as duas precisam commitar juntas.
//!
//! Nenhuma das rotas cria linha: cidade é dado de instalação e o par
//! `(item_index, npc_id)` é catálogo por mercador. Alvo ausente é `404`;
//! `expected_*` divergente é `409` e não escreve.

use crate::contrato::erro::ErroContrato;
use serde_json::{json, Value};

/// Menor alíquota aceita por `ck_city_imposto` (`0011`).
pub const TAX_RATE_BPS_MIN: i64 = 0;
/// Maior alíquota aceita por `ck_city_imposto` (`0011`).
pub const TAX_RATE_BPS_MAX: i64 = 10_000;

/// Erro de imposto/preço, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroEconomia {
    /// A cidade do caminho não existe (`404`).
    CidadeNaoEncontrada,
    /// O par `(item_index, npc_id)` não existe (`404`).
    ItemNaoEncontrado,
    /// Algum `expected_*` diverge do estado atual (`409`).
    EstadoDivergente,
    /// Alíquota fora de 0–10.000 ou preço negativo (`422`).
    RegraViolacao,
    /// JSON inválido, campo ausente ou tipo errado (`400`).
    CorpoInvalido,
    /// `X-Staff-Person-Id` ausente ou inválido (`400`).
    StaffInvalido,
    /// Falha de banco ou de privilégio (`503`).
    BancoIndisponivel,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

impl ErroEconomia {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroEconomia::CidadeNaoEncontrada | ErroEconomia::ItemNaoEncontrado => 404,
            ErroEconomia::EstadoDivergente
            | ErroEconomia::IdempotenciaReusada
            | ErroEconomia::IdempotenciaEmExecucao => 409,
            ErroEconomia::RegraViolacao => 422,
            ErroEconomia::CorpoInvalido | ErroEconomia::StaffInvalido => 400,
            ErroEconomia::BancoIndisponivel => 503,
            ErroEconomia::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroEconomia::CidadeNaoEncontrada | ErroEconomia::ItemNaoEncontrado => "ADM_NOT_FOUND",
            ErroEconomia::EstadoDivergente => "ADM_STATE_MISMATCH",
            ErroEconomia::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroEconomia::CorpoInvalido => "ADM_INVALID_BODY",
            ErroEconomia::StaffInvalido => "ADM_INVALID_HEADER",
            ErroEconomia::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroEconomia::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroEconomia::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroEconomia::ErroInterno => "ADM_INTERNAL",
        }
    }
}
impl ErroContrato for ErroEconomia {
    fn status(&self) -> u16 {
        ErroEconomia::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroEconomia::codigo(*self)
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_de_imposto_valido_e_lido() {
        let corpo =
            CorpoImposto::de_json(r#"{"tax_rate_bps":500,"expected_tax_rate_bps":1000}"#).unwrap();
        assert_eq!(corpo.tax_rate_bps, 500);
        assert_eq!(corpo.expected_tax_rate_bps, 1000);
        assert_eq!(corpo.validar(), Ok(()));
        assert_eq!(
            CorpoImposto::de_json(r#"{"tax_rate_bps":0,"expected_tax_rate_bps":10000}"#)
                .unwrap()
                .validar(),
            Ok(())
        );
        assert_eq!(
            CorpoImposto::de_json(r#"{"tax_rate_bps":10000,"expected_tax_rate_bps":0}"#)
                .unwrap()
                .validar(),
            Ok(())
        );
    }

    #[test]
    fn imposto_fora_da_faixa_e_422() {
        for valor in [-1, 10_001, i64::MAX] {
            let corpo = CorpoImposto {
                tax_rate_bps: valor,
                expected_tax_rate_bps: 1000,
            };
            assert_eq!(corpo.validar(), Err(ErroEconomia::RegraViolacao));
        }
    }

    #[test]
    fn campos_de_imposto_ausentes_ou_com_tipo_errado_sao_400() {
        assert_eq!(
            CorpoImposto::de_json(r#"{"tax_rate_bps":500}"#),
            Err(ErroEconomia::CorpoInvalido)
        );
        assert_eq!(
            CorpoImposto::de_json(r#"{"tax_rate_bps":"500","expected_tax_rate_bps":1000}"#),
            Err(ErroEconomia::CorpoInvalido)
        );
        assert_eq!(
            CorpoImposto::de_json(r#"{"expected_tax_rate_bps":1000}"#),
            Err(ErroEconomia::CorpoInvalido)
        );
        assert_eq!(
            CorpoImposto::de_json("não é json"),
            Err(ErroEconomia::CorpoInvalido)
        );
    }

    #[test]
    fn corpo_de_preco_valido_e_lido() {
        let corpo = CorpoPreco::de_json(
            r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":1000,"expected_sell_price":700}"#,
        )
        .unwrap();
        assert_eq!(corpo.buy_price, 1200);
        assert_eq!(corpo.sell_price, 800);
        assert_eq!(corpo.expected_buy_price, 1000);
        assert_eq!(corpo.expected_sell_price, 700);
        assert_eq!(corpo.validar(), Ok(()));
    }

    #[test]
    fn preco_negativo_e_422() {
        for (buy, sell) in [(-1, 0), (0, -1), (i64::MIN, 0)] {
            let corpo = CorpoPreco {
                buy_price: buy,
                sell_price: sell,
                expected_buy_price: 0,
                expected_sell_price: 0,
            };
            assert_eq!(corpo.validar(), Err(ErroEconomia::RegraViolacao));
        }
    }

    #[test]
    fn campos_de_preco_ausentes_ou_com_tipo_errado_sao_400() {
        assert_eq!(
            CorpoPreco::de_json(r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":1000}"#),
            Err(ErroEconomia::CorpoInvalido)
        );
        assert_eq!(
            CorpoPreco::de_json(
                r#"{"buy_price":"1200","sell_price":800,"expected_buy_price":1000,"expected_sell_price":700}"#
            ),
            Err(ErroEconomia::CorpoInvalido)
        );
        assert_eq!(
            CorpoPreco::de_json("não é json"),
            Err(ErroEconomia::CorpoInvalido)
        );
    }

    #[test]
    fn respostas_tem_a_forma_do_contrato() {
        let imposto = RespostaImposto {
            code: "armia".into(),
            tax_rate_bps: 500,
            updated_at: "2026-12-01T12:00:00Z".into(),
            audit_id: 9,
        };
        let valor: Value = serde_json::from_str(&imposto.para_json()).unwrap();
        assert_eq!(valor["code"], "armia");
        assert_eq!(valor["tax_rate_bps"], 500);
        assert_eq!(valor["audit_id"], 9);

        let preco = RespostaPreco {
            item_index: 100,
            npc_id: 7,
            buy_price: 1200,
            sell_price: 800,
            updated_at: "2026-12-01T12:00:00Z".into(),
            audit_id: 10,
        };
        let valor: Value = serde_json::from_str(&preco.para_json()).unwrap();
        assert_eq!(valor["item_index"], 100);
        assert_eq!(valor["npc_id"], 7);
        assert_eq!(valor["buy_price"], 1200);
        assert_eq!(valor["sell_price"], 800);
        assert_eq!(valor["audit_id"], 10);
    }
}
