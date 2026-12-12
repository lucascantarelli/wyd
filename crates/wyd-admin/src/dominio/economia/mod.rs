//! Imposto de cidade e preço de item — `PUT /cities/{code}/tax` e
//! `PUT /items/{item_index}/prices/{npc_id}` (RF-ADM-006/007, C4 §4.6/§4.7).
//!
//! A forma pura das duas ações vive aqui: leitura do corpo, faixa da alíquota,
//! preços não negativos e o estado devolvido no `200`. A escrita real —
//! `UPDATE` em `game.city`/`game.item_price` e `ops.audit_log` — fica em
//! [`crate::bootstrap::banco`], porque as duas precisam commitar juntas.
//!
//! Nenhuma das rotas cria linha: cidade é dado de instalação e o par
//! `(item_index, npc_id)` é catálogo por mercador. Alvo ausente é `404`;
//! `expected_*` divergente é `409` e não escreve.

use crate::dominio::erro::ErroDominio;

pub mod imposto;
pub mod preco;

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

impl ErroDominio for ErroEconomia {
    fn status(&self) -> u16 {
        ErroEconomia::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroEconomia::codigo(*self)
    }
}

#[cfg(test)]
mod testes {
    use super::imposto::*;
    use super::preco::*;
    use super::*;
    use serde_json::Value;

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
