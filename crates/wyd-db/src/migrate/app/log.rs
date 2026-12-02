//! Eventos do runner para quem observa a execução.
//!
//! O contrato é deliberadamente pobre: um evento por arquivo aplicado, um evento
//! de erro com o mesmo identificador e um resumo final. Nenhum evento carrega
//! DSN, SQL, senha ou PII — só versão, slug, contagens e durações. A formatação
//! (texto, JSON ou span de tracing) é do binário que implementa [`Log`].

use crate::migrate::migration::version::{Slug, Version};
use crate::migrate::{DriftCounts, Report};
use std::time::Duration;

/// Resumo final de uma execução, derivado do [`Report`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resumo {
    /// Versões aplicadas nesta execução.
    pub applied: usize,
    /// Versões que já estavam no ledger.
    pub skipped: usize,
    /// Versões que continuam pendentes.
    pub pending: usize,
    /// Achados por tipo de drift.
    pub drifts: DriftCounts,
    /// Espera pelo advisory lock; `None` quando o comando não o toma.
    pub lock_wait: Option<Duration>,
    /// Tempo total da execução.
    pub elapsed: Duration,
}

impl From<&Report> for Resumo {
    fn from(report: &Report) -> Self {
        Self {
            applied: report.applied.len(),
            skipped: report.skipped,
            pending: report.pending,
            drifts: report.drift_counts(),
            lock_wait: report.lock_wait,
            elapsed: report.elapsed,
        }
    }
}

/// Destino dos eventos do runner.
///
/// Implementações podem escrever em `stderr`, emitir spans de tracing ou, nos
/// testes, guardar os eventos em memória. A trait exige `Send + Sync` porque o
/// `run` é `async` e o destino é compartilhado entre os passos.
pub trait Log: Send + Sync {
    /// Um arquivo foi aplicado e commitado; `elapsed` é o custo do arquivo.
    fn arquivo(&self, versao: Version, slug: &Slug, elapsed: Duration);

    /// Um arquivo falhou antes do commit; o identificador é o mesmo do erro.
    fn erro(&self, versao: Version, slug: &Slug);

    /// A execução terminou com sucesso; `resumo` é o dado final.
    fn resumo(&self, resumo: &Resumo);
}

/// Implementação nula, usada por quem não quer observar nada.
#[derive(Debug, Default, Clone, Copy)]
pub struct SemLog;

impl Log for SemLog {
    fn arquivo(&self, _versao: Version, _slug: &Slug, _elapsed: Duration) {}

    fn erro(&self, _versao: Version, _slug: &Slug) {}

    fn resumo(&self, _resumo: &Resumo) {}
}
