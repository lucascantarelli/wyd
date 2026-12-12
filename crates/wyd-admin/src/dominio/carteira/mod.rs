//! Ajuste de carteira — `POST /accounts/{id}/wallet-adjustments` (RF-ADM-002, C4 §4.2).
//!
//! O módulo concentra a forma pura da ação: leitura e validação do corpo,
//! aritmética do saldo com o teto do campo do fio e a resposta `200`. A
//! transação real — carteira, lançamento em `account_ledger` e auditoria — vive
//! em [`crate::bootstrap::banco`], porque as três escritas precisam commitar juntas.
//!
//! `delta` não pode ser zero, `reason` tem 1–64 caracteres e `expected_coin` é
//! obrigatório. O saldo resultante precisa caber em `0..=2147483647`, o mesmo
//! intervalo de `ck_account_wallet_coin` (`0005`).
use crate::dominio::erro::ErroDominio;

pub mod ajuste;
pub mod moeda;

/// Tamanho máximo do `reason`, em caracteres.
pub const MOTIVO_MAX: usize = 64;
/// Erro do ajuste de carteira, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroCarteira {
    /// A conta ou a carteira não existe (`404`).
    CarteiraNaoEncontrada,
    /// `expected_coin` diverge do saldo atual (`409`).
    EstadoDivergente,
    /// Saldo resultante fora de `0..=2147483647` ou corpo fora da regra (`422`).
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

impl ErroCarteira {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroCarteira::CarteiraNaoEncontrada => 404,
            ErroCarteira::EstadoDivergente => 409,
            ErroCarteira::RegraViolacao => 422,
            ErroCarteira::CorpoInvalido | ErroCarteira::StaffInvalido => 400,
            ErroCarteira::IdempotenciaReusada | ErroCarteira::IdempotenciaEmExecucao => 409,
            ErroCarteira::BancoIndisponivel => 503,
            ErroCarteira::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroCarteira::CarteiraNaoEncontrada => "ADM_NOT_FOUND",
            ErroCarteira::EstadoDivergente => "ADM_STATE_MISMATCH",
            ErroCarteira::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroCarteira::CorpoInvalido => "ADM_INVALID_BODY",
            ErroCarteira::StaffInvalido => "ADM_INVALID_HEADER",
            ErroCarteira::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroCarteira::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroCarteira::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroCarteira::ErroInterno => "ADM_INTERNAL",
        }
    }
}

impl ErroDominio for ErroCarteira {
    fn status(&self) -> u16 {
        ErroCarteira::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroCarteira::codigo(*self)
    }
}

#[cfg(test)]
mod testes {
    use super::ajuste::*;
    use super::moeda::*;
    use super::*;
    use serde_json::Value;

    #[test]
    fn corpo_valido_e_lido() {
        let corpo = CorpoAjuste::de_json(
            r#"{"delta":-1500,"reason":"estorno manual","expected_coin":4000}"#,
        )
        .unwrap();
        assert_eq!(corpo.delta, -1500);
        assert_eq!(corpo.reason, "estorno manual");
        assert_eq!(corpo.expected_coin, 4000);
        assert_eq!(corpo.validar(), Ok(()));
    }

    #[test]
    fn campo_ausente_ou_tipo_errado_e_400() {
        assert_eq!(
            CorpoAjuste::de_json(r#"{"reason":"x","expected_coin":1}"#),
            Err(ErroCarteira::CorpoInvalido)
        );
        assert_eq!(
            CorpoAjuste::de_json(r#"{"delta":"1","reason":"x","expected_coin":1}"#),
            Err(ErroCarteira::CorpoInvalido)
        );
        assert_eq!(
            CorpoAjuste::de_json(r#"{"delta":1,"expected_coin":1}"#),
            Err(ErroCarteira::CorpoInvalido)
        );
        assert_eq!(
            CorpoAjuste::de_json("não é json"),
            Err(ErroCarteira::CorpoInvalido)
        );
    }

    #[test]
    fn delta_zero_e_motivo_invalido_sao_422() {
        let mut corpo = CorpoAjuste {
            delta: 0,
            reason: "x".into(),
            expected_coin: 1,
        };
        assert_eq!(corpo.validar(), Err(ErroCarteira::RegraViolacao));

        corpo.delta = 1;
        corpo.reason = String::new();
        assert_eq!(corpo.validar(), Err(ErroCarteira::RegraViolacao));

        corpo.reason = "   ".into();
        assert_eq!(corpo.validar(), Err(ErroCarteira::RegraViolacao));

        corpo.reason = "a".repeat(MOTIVO_MAX + 1);
        assert_eq!(corpo.validar(), Err(ErroCarteira::RegraViolacao));

        corpo.reason = "a".repeat(MOTIVO_MAX);
        assert_eq!(corpo.validar(), Ok(()));
    }

    #[test]
    fn saldo_respeita_piso_teto_e_estouro() {
        assert_eq!(calcular_novo_saldo(4000, -1500), Ok(2500));
        assert_eq!(calcular_novo_saldo(0, 1), Ok(1));
        assert_eq!(
            calcular_novo_saldo(MOEDA_MAX, 1),
            Err(ErroCarteira::RegraViolacao)
        );
        assert_eq!(calcular_novo_saldo(0, -1), Err(ErroCarteira::RegraViolacao));
        assert_eq!(
            calcular_novo_saldo(MOEDA_MAX, i64::MAX),
            Err(ErroCarteira::RegraViolacao)
        );
    }

    #[test]
    fn resposta_tem_a_forma_do_contrato() {
        let resposta = RespostaAjuste {
            account_id: 42,
            coin: 2500,
            ledger_id: 771,
            audit_id: 9002,
        };
        let valor: Value = serde_json::from_str(&resposta.para_json()).unwrap();
        assert_eq!(valor["account_id"], 42);
        assert_eq!(valor["coin"], 2500);
        assert_eq!(valor["ledger_id"], 771);
        assert_eq!(valor["audit_id"], 9002);
    }
}
