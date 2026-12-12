//! estado — regra pura do agregado, sem I/O.

use super::acao::{CorpoModeracao, RespostaModeracao};
use super::ErroModeracao;
use std::collections::HashMap;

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

/// Alias em inglês para `RepositorioModeracao`.
pub type ModerationStore = RepositorioModeracao;
