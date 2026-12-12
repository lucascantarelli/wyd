//! Runner de migrations da 0.1.0 — fachada pública.
//!
//! O contrato completo está em `planejamento-0.1.0/wyd-db/src/migrate/spec.md`.
//! Nenhuma leitura de ambiente ou construção de adapter mora aqui: o binário
//! monta [`configuracao::MigrateConfig`] e injeta as portas.

pub mod adaptador;
pub mod aplicacao;
pub mod configuracao;
pub mod erro;
pub mod serie;
pub mod porta;

use erro::MigrateError;
use serie::plano::{Drift, DriftKind};
use serie::versao::Version;
use porta::{AdvisoryLock, Ledger, MigrationExecutor, Source};
use std::time::Duration;

/// Comando aceito pelo runner.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Relata o estado da série; com `check`, drift vira falha.
    Status {
        /// Se `true`, qualquer drift faz o comando terminar em erro.
        check: bool,
    },
    /// Aplica as migrations pendentes; com `dry_run`, só relata.
    Apply {
        /// Se `true`, não executa SQL nem grava no ledger.
        dry_run: bool,
    },
    /// Reverte migrations até o alvo indicado.
    Down {
        /// Onde a reversão deve parar.
        to: DownTo,
    },
}

/// Alvo do `down`; `Empty` é o reset de desenvolvimento.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownTo {
    /// Remove todas as migrations aplicadas (reset de desenvolvimento).
    Empty,
    /// Para na versão indicada, inclusive.
    Version(Version),
}

/// Resultado de uma execução.
///
/// É dado: o runner não formata nem escreve — quem apresenta é o binário, via
/// [`aplicacao::eventos::Log`].
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Versões aplicadas nesta execução, em ordem crescente.
    pub applied: Vec<Version>,
    /// Quantas já estavam aplicadas e foram puladas.
    pub skipped: usize,
    /// Quantas continuam pendentes ao fim da execução.
    pub pending: usize,
    /// Drifts encontrados, em ordem crescente de versão.
    pub findings: Vec<Drift>,
    /// Tempo total da execução, do carregamento da série ao último commit.
    pub elapsed: Duration,
    /// Tempo gasto esperando o advisory lock; `None` quando o comando não o toma.
    pub lock_wait: Option<Duration>,
}

impl Report {
    /// Contagem descritiva dos achados, por tipo; não cria limiar nem alerta.
    #[must_use]
    pub fn drift_counts(&self) -> DriftCounts {
        let mut counts = DriftCounts::default();
        for drift in &self.findings {
            match drift.kind {
                DriftKind::Checksum => counts.checksum += 1,
                DriftKind::Slug => counts.slug += 1,
                DriftKind::MissingFile => counts.missing_file += 1,
            }
        }
        counts.total = self.findings.len();
        counts
    }
}

/// Achados do `Report`, por tipo de drift.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DriftCounts {
    /// Arquivos cujo conteúdo diverge do ledger.
    pub checksum: usize,
    /// Arquivos cujo slug diverge do ledger.
    pub slug: usize,
    /// Versões no ledger sem arquivo no disco.
    pub missing_file: usize,
    /// Soma dos três tipos.
    pub total: usize,
}

/// Fachada do runner; tudo é injetado e nenhum evento é emitido.
pub async fn run<B, S>(command: Command, backend: &B, source: &S) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    S: Source,
{
    aplicacao::executor::run(command, backend, source).await
}

/// Fachada do runner que emite eventos de log tipados durante a execução.
pub async fn run_com<B, S, L>(
    command: Command,
    backend: &B,
    source: &S,
    log: &L,
) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    S: Source,
    L: aplicacao::eventos::Log + ?Sized,
{
    aplicacao::executor::run_com(command, backend, source, log).await
}
