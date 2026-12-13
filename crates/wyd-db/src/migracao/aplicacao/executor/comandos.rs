//! Comandos `status`, `apply` e `down` do runner.

use crate::migracao::aplicacao::eventos::Log;
use crate::migracao::erro::MigrateError;
use crate::migracao::porta::{AdvisoryLock, Ledger, MigrationExecutor};
use crate::migracao::serie::aplicada::AppliedMigration;
use crate::migracao::serie::conjunto::MigrationSet;
use crate::migracao::serie::plano::{self, Plan};
use crate::migracao::serie::versao::Version;
use crate::migracao::{DownTo, Report};
use std::time::{Duration, Instant};

use super::execucao::{apply_one, undo_one};
use super::{inspect, take_lock};

/// Versões a desfazer, da maior para a menor, conforme o alvo do comando.
fn down_targets(applied: &[AppliedMigration], to: DownTo) -> Vec<Version> {
    let mut alvos: Vec<_> = applied
        .iter()
        .filter(|migration| match to {
            DownTo::Empty => true,
            DownTo::Version(version) => migration.version > version,
        })
        .map(|migration| migration.version)
        .collect();
    alvos.sort_unstable_by(|a, b| b.cmp(a));
    alvos
}

/// Relatório de um comando que tomou o lock; esses comandos não devolvem achado.
fn report(
    applied: Vec<Version>,
    skipped: usize,
    pending: usize,
    lock_wait: Duration,
    inicio: Instant,
) -> Report {
    Report {
        applied,
        skipped,
        pending,
        findings: Vec::new(),
        elapsed: inicio.elapsed(),
        lock_wait: Some(lock_wait),
    }
}

pub(super) async fn status<B, L>(
    backend: &B,
    set: &MigrationSet,
    check: bool,
    log: &L,
    inicio: Instant,
) -> Result<Report, MigrateError>
where
    B: Ledger,
    L: Log + ?Sized,
{
    let applied = backend.applied().await.map_err(MigrateError::Ledger)?;
    let plano = plano::plan(set, &applied);
    let findings = match &plano {
        Plan::Drift(findings) => findings.clone(),
        Plan::Apply(_) | Plan::UpToDate => Vec::new(),
    };
    let pending = pending_count(set, &applied, &plano);
    if check && !findings.is_empty() {
        return Err(MigrateError::Drift(findings));
    }
    let report = Report {
        applied: Vec::new(),
        skipped: applied.len(),
        pending,
        findings,
        elapsed: inicio.elapsed(),
        lock_wait: None,
    };
    log.resumo(&(&report).into());
    Ok(report)
}

pub(super) async fn apply<B, L>(
    backend: &B,
    set: &MigrationSet,
    log: &L,
    inicio: Instant,
) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    L: Log + ?Sized,
{
    let lock = take_lock(backend).await?;
    let (applied, plano) = inspect(backend, set).await?;
    let versions = match plano {
        Plan::Drift(findings) => return Err(MigrateError::Drift(findings)),
        Plan::UpToDate => Vec::new(),
        Plan::Apply(versions) => versions,
    };

    let mut applied_now = Vec::with_capacity(versions.len());
    for version in versions {
        apply_one(backend, set, version, log).await?;
        applied_now.push(version);
    }

    let report = report(applied_now, applied.len(), 0, lock.wait, inicio);
    log.resumo(&(&report).into());
    Ok(report)
}

pub(super) async fn down<B, L>(
    backend: &B,
    set: &MigrationSet,
    to: DownTo,
    log: &L,
    inicio: Instant,
) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    L: Log + ?Sized,
{
    let lock = take_lock(backend).await?;
    let (applied, plano) = inspect(backend, set).await?;
    if let Plan::Drift(findings) = plano {
        return Err(MigrateError::Drift(findings));
    }

    let alvos = down_targets(&applied, to);
    let mut desfeitas = Vec::with_capacity(alvos.len());
    for version in alvos {
        undo_one(backend, set, version, log).await?;
        desfeitas.push(version);
    }

    let restantes = applied.len().saturating_sub(desfeitas.len());
    let report = report(
        desfeitas,
        restantes,
        set.len().saturating_sub(restantes),
        lock.wait,
        inicio,
    );
    log.resumo(&(&report).into());
    Ok(report)
}

fn pending_count(
    set: &MigrationSet,
    applied: &[crate::migracao::serie::aplicada::AppliedMigration],
    plano: &Plan,
) -> usize {
    match plano {
        Plan::UpToDate => 0,
        Plan::Apply(versions) => versions.len(),
        Plan::Drift(_) => set.len().saturating_sub(applied.len()),
    }
}
