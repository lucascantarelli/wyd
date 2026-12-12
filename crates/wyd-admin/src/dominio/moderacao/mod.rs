//! Moderação de conta — `POST /accounts/{id}/moderation` (RF-ADM-001, C4 §4.1).
//!
//! ## Escopo desta entrega
//!
//! A validação do corpo, a conferência otimista (`expected_blocked`), a regra do
//! motivo (obrigatório e não vazio ao bloquear, 1–500 caracteres), o estado de
//! `blocked_at`/`blocked_by` e a linha de auditoria vivem aqui, com um
//! `RepositorioModeracao` **de referência em memória** para teste.
//!
//! A persistência real é a tabela `game.account_moderation` mais
//! `ops.audit_log`, escritas na **mesma transação** pelo módulo [`crate::bootstrap::banco`]
//! (ver `planejamento-0.1.0/wyd-admin/docs/specs/acoes.md` §1). O
//! `RepositorioModeracao` continua sendo só a referência em memória: ele não
//! substitui a transação e não finge durabilidade.
use crate::dominio::erro::ErroDominio;

pub mod acao;
pub mod estado;

/// Erro da moderação, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroModeracao {
    /// Conta inexistente (`404`).
    ContaNaoEncontrada,
    /// `expected_blocked` diverge do estado atual (`409`).
    EstadoDivergente,
    /// Motivo ausente, vazio ou acima de 500 caracteres ao bloquear (`422`).
    MotivoInvalido,
    /// JSON inválido, campo ausente ou tipo errado (`400`).
    CorpoInvalido,
    /// Falha de banco simulada no nível de referência (`503`).
    BancoIndisponivel,
    /// O staff de `X-Staff-Person-Id` não existe (`400`).
    StaffInvalido,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

/// Alias em inglês para [`ErroModeracao`].
pub type ModerationError = ErroModeracao;

impl ErroModeracao {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroModeracao::ContaNaoEncontrada => 404,
            ErroModeracao::EstadoDivergente => 409,
            ErroModeracao::MotivoInvalido => 422,
            ErroModeracao::CorpoInvalido | ErroModeracao::StaffInvalido => 400,
            ErroModeracao::IdempotenciaReusada | ErroModeracao::IdempotenciaEmExecucao => 409,
            ErroModeracao::BancoIndisponivel => 503,
            ErroModeracao::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroModeracao::ContaNaoEncontrada => "ADM_NOT_FOUND",
            ErroModeracao::EstadoDivergente => "ADM_STATE_MISMATCH",
            ErroModeracao::MotivoInvalido => "ADM_RULE_VIOLATION",
            ErroModeracao::CorpoInvalido => "ADM_INVALID_BODY",
            ErroModeracao::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroModeracao::StaffInvalido => "ADM_INVALID_HEADER",
            ErroModeracao::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroModeracao::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroModeracao::ErroInterno => "ADM_INTERNAL",
        }
    }
}

impl ErroDominio for ErroModeracao {
    fn status(&self) -> u16 {
        ErroModeracao::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroModeracao::codigo(*self)
    }
}
#[cfg(test)]
mod testes {
    use super::acao::*;
    use super::estado::*;
    use super::*;

    fn corpo(blocked: bool, expected: bool, reason: Option<&str>) -> CorpoModeracao {
        CorpoModeracao {
            blocked,
            expected_blocked: expected,
            reason: reason.map(str::to_string),
        }
    }

    #[test]
    fn bloqueia_e_desbloqueia_com_historico_e_auditoria() {
        let mut repo = RepositorioModeracao::novo();
        repo.abrir_conta(42);

        let resposta = repo
            .moderar(
                42,
                7,
                &corpo(true, false, Some("multibox confirmado")),
                "trace-1",
                "2026-12-01T12:00:00Z",
            )
            .unwrap();
        assert!(resposta.blocked);
        assert_eq!(resposta.blocked_at.as_deref(), Some("2026-12-01T12:00:00Z"));
        assert_eq!(resposta.audit_id, 1);

        let conta = repo.conta(42).unwrap();
        assert!(conta.blocked);
        assert_eq!(conta.blocked_by, Some(7));
        assert_eq!(conta.reason.as_deref(), Some("multibox confirmado"));

        let auditoria = repo.auditoria();
        assert_eq!(auditoria.len(), 1);
        assert_eq!(auditoria[0].action, "admin.account.moderate");
        assert_eq!(auditoria[0].target, "account:42");
        assert_eq!(auditoria[0].trace_id, "trace-1");
        assert!(!auditoria[0].before_blocked);
        assert!(auditoria[0].after_blocked);

        let resposta = repo
            .moderar(
                42,
                7,
                &corpo(false, true, None),
                "trace-2",
                "2026-12-01T13:00:00Z",
            )
            .unwrap();
        assert!(!resposta.blocked);
        assert_eq!(resposta.blocked_at, None);

        let conta = repo.conta(42).unwrap();
        assert!(!conta.blocked);
        assert_eq!(conta.blocked_by, Some(7));
        assert_eq!(conta.reason.as_deref(), Some("multibox confirmado"));
        assert_eq!(repo.auditoria().len(), 2);
        assert_eq!(repo.auditoria()[1].id, 2);
        assert!(repo.auditoria()[1].before_blocked);
        assert!(!repo.auditoria()[1].after_blocked);
    }

    #[test]
    fn estado_divergente_nao_grava() {
        let mut repo = RepositorioModeracao::novo();
        repo.abrir_conta(42);
        let erro = repo
            .moderar(42, 7, &corpo(true, true, Some("x")), "t", "agora")
            .unwrap_err();
        assert_eq!(erro, ErroModeracao::EstadoDivergente);
        assert!(repo.auditoria().is_empty());
        assert!(!repo.conta(42).unwrap().blocked);
    }

    #[test]
    fn motivo_invalido_ao_bloquear() {
        let mut repo = RepositorioModeracao::novo();
        repo.abrir_conta(42);
        for motivo in [None, Some(""), Some("   ")] {
            let erro = repo
                .moderar(42, 7, &corpo(true, false, motivo), "t", "agora")
                .unwrap_err();
            assert_eq!(erro, ErroModeracao::MotivoInvalido);
        }
        let longo = "a".repeat(MOTIVO_MAX + 1);
        let erro = repo
            .moderar(42, 7, &corpo(true, false, Some(&longo)), "t", "agora")
            .unwrap_err();
        assert_eq!(erro, ErroModeracao::MotivoInvalido);
        assert!(repo.auditoria().is_empty());
    }

    #[test]
    fn motivo_ignorado_ao_desbloquear() {
        let mut repo = RepositorioModeracao::novo();
        repo.abrir_conta(42);
        repo.moderar(42, 7, &corpo(true, false, Some("x")), "t", "agora")
            .unwrap();
        repo.moderar(42, 7, &corpo(false, true, None), "t", "agora")
            .unwrap();
        assert!(!repo.conta(42).unwrap().blocked);
    }

    #[test]
    fn conta_inexistente() {
        let mut repo = RepositorioModeracao::novo();
        let erro = repo
            .moderar(99, 7, &corpo(true, false, Some("x")), "t", "agora")
            .unwrap_err();
        assert_eq!(erro, ErroModeracao::ContaNaoEncontrada);
    }

    #[test]
    fn corpo_json_valido_e_invalido() {
        let ok =
            CorpoModeracao::de_json(r#"{"blocked":true,"reason":"x","expected_blocked":false}"#)
                .unwrap();
        assert!(ok.blocked);
        assert_eq!(ok.reason.as_deref(), Some("x"));

        assert_eq!(
            CorpoModeracao::de_json("{").unwrap_err(),
            ErroModeracao::CorpoInvalido
        );
        assert_eq!(
            CorpoModeracao::de_json(r#"{"blocked":"sim","expected_blocked":false}"#).unwrap_err(),
            ErroModeracao::CorpoInvalido
        );
        assert_eq!(
            CorpoModeracao::de_json(r#"{"blocked":true}"#).unwrap_err(),
            ErroModeracao::CorpoInvalido
        );
    }

    #[test]
    fn erro_mapeia_status_e_codigo() {
        assert_eq!(
            (
                ErroModeracao::ContaNaoEncontrada.status(),
                ErroModeracao::ContaNaoEncontrada.codigo()
            ),
            (404, "ADM_NOT_FOUND")
        );
        assert_eq!(
            (
                ErroModeracao::EstadoDivergente.status(),
                ErroModeracao::EstadoDivergente.codigo()
            ),
            (409, "ADM_STATE_MISMATCH")
        );
        assert_eq!(
            (
                ErroModeracao::MotivoInvalido.status(),
                ErroModeracao::MotivoInvalido.codigo()
            ),
            (422, "ADM_RULE_VIOLATION")
        );
    }
}
