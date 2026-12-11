//! Custódia de item do mercado — C4 §4.9–§4.12 (ADM-10).
//!
//! O módulo concentra a forma pura das quatro operações: leitura e validação
//! do corpo, estados aceitos, erros tipados e os corpos de resposta. A
//! transação real — `game.character_item`, `game.market_escrow` e
//! `ops.audit_log` — vive em [`crate::banco`], porque cada operação move a
//! instância e grava a trilha na mesma transação.

use crate::contrato::erro::ErroContrato;
use serde_json::{json, Value};

/// Primeiro slot da mochila; 0–15 é equipamento.
pub const SLOT_MOCHILA_MIN: i64 = 16;
/// Último slot aceito pelo schema (`ck_character_item_slot`).
pub const SLOT_MAX: i64 = 79;
/// Motivo de devolução por fim de leilão.
pub const MOTIVO_EXPIRADO: &str = "expirado";
/// Motivo de devolução por disputa favorável ao vendedor.
pub const MOTIVO_DISPUTA_VENDEDOR: &str = "disputa_vendedor";

/// Erro da custódia, mapeado para o envelope do contrato C4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroMercado {
    /// Personagem não existe (`404`).
    PersonagemNaoEncontrado,
    /// Custódia não existe (`404`).
    CustodiaNaoEncontrada,
    /// O slot consultado está vazio (`404`).
    SlotVazio,
    /// O personagem pertence a outra conta (`403`).
    ContaDivergente,
    /// `expected_item_index` ou `expected_state` diverge (`409`).
    EstadoDivergente,
    /// O mesmo `listing_ref` já tem custódia retida (`409`).
    ItemJaCustodiado,
    /// A custódia não está no estado exigido (`409`).
    EstadoCustodia,
    /// Não há slot livre em 16–79 (`409`).
    InventarioCheio,
    /// Slot fora de 0–79, motivo inválido ou campo fora da faixa (`422`).
    RegraViolacao,
    /// JSON inválido, campo ausente ou tipo errado (`400`).
    CorpoInvalido,
    /// Cabeçalho obrigatório ausente ou malformado (`400`).
    CabecalhoInvalido,
    /// `X-Staff-Person-Id` foi enviado em rota de custódia (`403`).
    StaffProibido,
    /// Falha de banco ou de privilégio (`503`).
    BancoIndisponivel,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

impl ErroMercado {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroMercado::PersonagemNaoEncontrado
            | ErroMercado::CustodiaNaoEncontrada
            | ErroMercado::SlotVazio => 404,
            ErroMercado::ContaDivergente | ErroMercado::StaffProibido => 403,
            ErroMercado::EstadoDivergente
            | ErroMercado::ItemJaCustodiado
            | ErroMercado::EstadoCustodia
            | ErroMercado::InventarioCheio
            | ErroMercado::IdempotenciaReusada
            | ErroMercado::IdempotenciaEmExecucao => 409,
            ErroMercado::RegraViolacao => 422,
            ErroMercado::CorpoInvalido | ErroMercado::CabecalhoInvalido => 400,
            ErroMercado::BancoIndisponivel => 503,
            ErroMercado::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroMercado::PersonagemNaoEncontrado
            | ErroMercado::CustodiaNaoEncontrada
            | ErroMercado::SlotVazio => "ADM_NOT_FOUND",
            ErroMercado::ContaDivergente | ErroMercado::StaffProibido => "ADM_FORBIDDEN",
            ErroMercado::EstadoDivergente => "ADM_STATE_MISMATCH",
            ErroMercado::ItemJaCustodiado => "ADM_ITEM_ALREADY_HELD",
            ErroMercado::EstadoCustodia => "ADM_ESCROW_STATE",
            ErroMercado::InventarioCheio => "ADM_INVENTORY_FULL",
            ErroMercado::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroMercado::CorpoInvalido => "ADM_INVALID_BODY",
            ErroMercado::CabecalhoInvalido => "ADM_INVALID_HEADER",
            ErroMercado::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroMercado::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroMercado::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroMercado::ErroInterno => "ADM_INTERNAL",
        }
    }
}

impl ErroContrato for ErroMercado {
    fn status(&self) -> u16 {
        ErroMercado::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroMercado::codigo(*self)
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_custodia_valido_e_limites() {
        let corpo =
            CorpoCustodia::de_json(r#"{"slot":12,"expected_item_index":1234,"listing_ref":5001}"#)
                .unwrap();
        assert_eq!(corpo.slot, 12);
        assert_eq!(corpo.expected_item_index, 1234);
        assert_eq!(corpo.listing_ref, 5001);
        assert_eq!(corpo.validar(), Ok(()));

        let mut limite = corpo.clone();
        limite.slot = 0;
        assert_eq!(limite.validar(), Ok(()));
        limite.slot = SLOT_MAX;
        assert_eq!(limite.validar(), Ok(()));
        limite.slot = SLOT_MAX + 1;
        assert_eq!(limite.validar(), Err(ErroMercado::RegraViolacao));

        assert_eq!(
            CorpoCustodia::de_json(r#"{"slot":12,"listing_ref":5001}"#),
            Err(ErroMercado::CorpoInvalido)
        );
        assert_eq!(
            CorpoCustodia::de_json("não é json"),
            Err(ErroMercado::CorpoInvalido)
        );
    }

    #[test]
    fn corpo_custodia_recusa_indice_e_anuncio_invalidos() {
        let mut corpo = CorpoCustodia {
            slot: 12,
            expected_item_index: 1,
            listing_ref: 1,
        };
        corpo.expected_item_index = -1;
        assert_eq!(corpo.validar(), Err(ErroMercado::RegraViolacao));
        corpo.expected_item_index = i32::MAX as i64 + 1;
        assert_eq!(corpo.validar(), Err(ErroMercado::RegraViolacao));
        corpo.expected_item_index = 1;
        corpo.listing_ref = 0;
        assert_eq!(corpo.validar(), Err(ErroMercado::RegraViolacao));
    }

    #[test]
    fn corpo_entrega_valida_personagem_e_estado() {
        let corpo =
            CorpoEntrega::de_json(r#"{"character_id":77,"expected_state":"retido"}"#).unwrap();
        assert_eq!(corpo.validar(), Ok(()));
        assert_eq!(
            CorpoEntrega::de_json(r#"{"expected_state":"retido"}"#),
            Err(ErroMercado::CorpoInvalido)
        );
        let invalido = CorpoEntrega {
            character_id: 0,
            expected_state: "retido".into(),
        };
        assert_eq!(invalido.validar(), Err(ErroMercado::RegraViolacao));
        let estado = CorpoEntrega {
            character_id: 1,
            expected_state: "sumiu".into(),
        };
        assert_eq!(estado.validar(), Err(ErroMercado::RegraViolacao));
    }

    #[test]
    fn devolucao_exige_motivo_da_lista_fechada() {
        let corpo =
            CorpoDevolucao::de_json(r#"{"expected_state":"retido","reason":"disputa_vendedor"}"#)
                .unwrap();
        assert_eq!(corpo.validar(), Ok(()));
        let mut invalido = corpo;
        invalido.reason = "outro".into();
        assert_eq!(invalido.validar(), Err(ErroMercado::RegraViolacao));
        assert_eq!(
            CorpoDevolucao::de_json(r#"{"expected_state":"retido"}"#),
            Err(ErroMercado::CorpoInvalido)
        );
    }

    #[test]
    fn cancelamento_valida_estado() {
        let corpo = CorpoCancelamento::de_json(r#"{"expected_state":"retido"}"#).unwrap();
        assert_eq!(corpo.validar(), Ok(()));
        let invalido = CorpoCancelamento {
            expected_state: "cancelado".into(),
        };
        assert_eq!(invalido.validar(), Err(ErroMercado::RegraViolacao));
    }

    #[test]
    fn erros_mapeiam_status_e_codigo() {
        assert_eq!(
            (
                ErroMercado::SlotVazio.status(),
                ErroMercado::SlotVazio.codigo()
            ),
            (404, "ADM_NOT_FOUND")
        );
        assert_eq!(
            (
                ErroMercado::StaffProibido.status(),
                ErroMercado::StaffProibido.codigo()
            ),
            (403, "ADM_FORBIDDEN")
        );
        assert_eq!(
            (
                ErroMercado::ItemJaCustodiado.status(),
                ErroMercado::ItemJaCustodiado.codigo()
            ),
            (409, "ADM_ITEM_ALREADY_HELD")
        );
        assert_eq!(
            (
                ErroMercado::InventarioCheio.status(),
                ErroMercado::InventarioCheio.codigo()
            ),
            (409, "ADM_INVENTORY_FULL")
        );
        assert_eq!(
            (
                ErroMercado::RegraViolacao.status(),
                ErroMercado::RegraViolacao.codigo()
            ),
            (422, "ADM_RULE_VIOLATION")
        );
    }

    #[test]
    fn respostas_tem_a_forma_do_contrato() {
        let custodia = RespostaCustodia {
            escrow_id: 91,
            state: "retido".into(),
            character_id: 7,
            item_index: 1234,
            qty: 1,
            refine: 9,
            ancient: false,
            gem_effect: 0,
            gem_value: 0,
            audit_id: 9101,
        };
        let valor: Value = serde_json::from_str(&custodia.para_json()).unwrap();
        assert_eq!(valor["escrow_id"], 91);
        assert_eq!(valor["state"], "retido");
        assert_eq!(valor["character_id"], 7);
        assert_eq!(valor["audit_id"], 9101);

        let movimento = RespostaMovimento {
            escrow_id: 91,
            state: "entregue".into(),
            slot: 16,
            audit_id: 9102,
        };
        let valor: Value = serde_json::from_str(&movimento.para_json()).unwrap();
        assert_eq!(valor["escrow_id"], 91);
        assert_eq!(valor["state"], "entregue");
        assert_eq!(valor["slot"], 16);
        assert_eq!(valor["audit_id"], 9102);
    }
}
