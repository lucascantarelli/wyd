//! Moderação de conta — `POST /accounts/{id}/moderation` (RF-ADM-001, C4 §4.1).
//!
//! ## Escopo desta entrega
//!
//! A validação do corpo, a conferência otimista (`expected_blocked`), a regra do
//! motivo (obrigatório e não vazio ao bloquear, 1–500 caracteres), o estado de
//! `blocked_at`/`blocked_by` e a linha de auditoria vivem aqui, com um
//! [`RepositorioModeracao`] **de referência em memória** para teste.
//!
//! A persistência real é a tabela `game.account_moderation` mais
//! `ops.audit_log`, escritas na **mesma transação** pelo módulo [`crate::banco`]
//! (ver `planejamento-0.1.0/wyd-admin/docs/specs/acoes.md` §1). O
//! [`RepositorioModeracao`] continua sendo só a referência em memória: ele não
//! substitui a transação e não finge durabilidade.

use crate::contrato::erro::ErroContrato;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Tamanho máximo do `reason`, em caracteres.
pub const MOTIVO_MAX: usize = 500;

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

/// Corpo de `POST /accounts/{id}/moderation`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoModeracao {
    /// Novo estado de bloqueio.
    pub blocked: bool,
    /// Motivo; obrigatório e não vazio quando `blocked = true`.
    pub reason: Option<String>,
    /// Estado esperado antes da ação (conferência otimista).
    pub expected_blocked: bool,
}

impl CorpoModeracao {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroModeracao> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroModeracao::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroModeracao::CorpoInvalido)?;
        let blocked = objeto
            .get("blocked")
            .and_then(Value::as_bool)
            .ok_or(ErroModeracao::CorpoInvalido)?;
        let expected_blocked = objeto
            .get("expected_blocked")
            .and_then(Value::as_bool)
            .ok_or(ErroModeracao::CorpoInvalido)?;
        let reason = match objeto.get("reason") {
            None | Some(Value::Null) => None,
            Some(Value::String(texto)) => Some(texto.clone()),
            Some(_) => return Err(ErroModeracao::CorpoInvalido),
        };
        Ok(Self {
            blocked,
            reason,
            expected_blocked,
        })
    }

    /// Valida a regra do motivo: obrigatório e não vazio ao bloquear.
    pub fn validar(&self) -> Result<(), ErroModeracao> {
        if self.blocked && !self.motivo_valido() {
            return Err(ErroModeracao::MotivoInvalido);
        }
        Ok(())
    }

    /// Verdadeiro quando o motivo atende a 1–500 caracteres.
    fn motivo_valido(&self) -> bool {
        self.reason
            .as_deref()
            .map(|motivo| {
                let n = motivo.chars().count();
                (1..=MOTIVO_MAX).contains(&n) && !motivo.trim().is_empty()
            })
            .unwrap_or(false)
    }
}
impl ErroContrato for ErroModeracao {
    fn status(&self) -> u16 {
        ErroModeracao::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroModeracao::codigo(*self)
    }
}
/// Estado de moderação de uma conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContaModeracao {
    /// Conta moderada.
    pub account_id: i64,
    /// Estado atual de bloqueio.
    pub blocked: bool,
    /// Instante do bloqueio; `None` quando desbloqueada.
    pub blocked_at: Option<String>,
    /// Staff que bloqueou; permanece como histórico após desbloquear.
    pub blocked_by: Option<i64>,
    /// Motivo do bloqueio; permanece como histórico após desbloquear.
    pub reason: Option<String>,
}

/// Linha de auditoria da ação (`ops.audit_log`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auditoria {
    /// Identificador sequencial no registro de referência.
    pub id: u64,
    /// Ação fechada do contrato.
    pub action: &'static str,
    /// Alvo no formato `account:<id>`.
    pub target: String,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// Estado antes da ação.
    pub before_blocked: bool,
    /// Estado depois da ação.
    pub after_blocked: bool,
    /// Staff autor (`X-Staff-Person-Id`).
    pub actor_person_id: i64,
}

/// Resposta `200` da moderação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaModeracao {
    /// Conta moderada.
    pub account_id: i64,
    /// Estado resultante.
    pub blocked: bool,
    /// Instante do bloqueio, ou `null` ao desbloquear.
    pub blocked_at: Option<String>,
    /// Identificador da auditoria.
    pub audit_id: u64,
}

impl RespostaModeracao {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "account_id": self.account_id,
            "blocked": self.blocked,
            "blocked_at": self.blocked_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}

/// Repositório de referência em memória — **não durável, para teste**.
///
/// Produção usa `game.account_moderation` + `ops.audit_log` na mesma transação
/// (`acoes.md` §1); esse caminho está **pendente de banco**.
#[derive(Debug, Default)]
pub struct RepositorioModeracao {
    contas: HashMap<i64, ContaModeracao>,
    auditoria: Vec<Auditoria>,
    proximo_audit_id: u64,
}

impl RepositorioModeracao {
    /// Cria um repositório vazio com a auditoria começando em 1.
    pub fn novo() -> Self {
        Self {
            proximo_audit_id: 1,
            ..Self::default()
        }
    }

    /// Registra uma conta existente (fixture de teste; em produção a conta vem do banco).
    pub fn abrir_conta(&mut self, account_id: i64) {
        self.contas.entry(account_id).or_insert(ContaModeracao {
            account_id,
            blocked: false,
            blocked_at: None,
            blocked_by: None,
            reason: None,
        });
    }

    /// Estado atual de uma conta.
    pub fn conta(&self, account_id: i64) -> Option<&ContaModeracao> {
        self.contas.get(&account_id)
    }

    /// Linhas de auditoria gravadas.
    pub fn auditoria(&self) -> &[Auditoria] {
        &self.auditoria
    }

    /// Bloqueia ou desbloqueia a conta, em uma única operação.
    ///
    /// `agora` é injetado para o teste; em produção o instante vem do
    /// `now()` do banco, na mesma transação.
    pub fn moderar(
        &mut self,
        account_id: i64,
        staff_person_id: i64,
        corpo: &CorpoModeracao,
        trace_id: &str,
        agora: &str,
    ) -> Result<RespostaModeracao, ErroModeracao> {
        let conta = self
            .contas
            .get(&account_id)
            .ok_or(ErroModeracao::ContaNaoEncontrada)?;
        if conta.blocked != corpo.expected_blocked {
            return Err(ErroModeracao::EstadoDivergente);
        }
        corpo.validar()?;

        let antes = conta.blocked;
        let conta = self
            .contas
            .get_mut(&account_id)
            .expect("conta conferida acima");
        conta.blocked = corpo.blocked;
        if corpo.blocked {
            conta.blocked_at = Some(agora.to_string());
            conta.blocked_by = Some(staff_person_id);
            conta.reason = corpo.reason.clone();
        } else {
            // `reason` e `blocked_by` permanecem como histórico (acoes.md §1).
            conta.blocked_at = None;
        }

        let audit_id = self.proximo_audit_id;
        self.proximo_audit_id += 1;
        self.auditoria.push(Auditoria {
            id: audit_id,
            action: "admin.account.moderate",
            target: format!("account:{account_id}"),
            trace_id: trace_id.to_string(),
            before_blocked: antes,
            after_blocked: corpo.blocked,
            actor_person_id: staff_person_id,
        });

        Ok(RespostaModeracao {
            account_id,
            blocked: conta.blocked,
            blocked_at: conta.blocked_at.clone(),
            audit_id,
        })
    }
}

/// Alias em inglês para [`RepositorioModeracao`].
pub type ModerationStore = RepositorioModeracao;

#[cfg(test)]
mod testes {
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
