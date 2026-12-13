//! Comandos `status`, `apply` e `down` do runner.

use crate::migracao::aplicacao::eventos::Eventos;
use crate::migracao::erro::ErroMigracao;
use crate::migracao::porta::{ExecutorMigracao, Historico, Trava};
use crate::migracao::serie::aplicada::MigracaoAplicada;
use crate::migracao::serie::conjunto::ConjuntoMigracoes;
use crate::migracao::serie::plano::{self, Plano};
use crate::migracao::serie::versao::Versao;
use crate::migracao::{Alvo, Relatorio};
use std::time::{Duration, Instant};

use super::execucao::{apply_one, undo_one};
use super::{inspect, take_lock};

/// Versões a desfazer, da maior para a menor, conforme o alvo do comando.
fn down_targets(applied: &[MigracaoAplicada], to: Alvo) -> Vec<Versao> {
    let mut alvos: Vec<_> = applied
        .iter()
        .filter(|migration| match to {
            Alvo::Vazia => true,
            Alvo::Versao(version) => migration.version > version,
        })
        .map(|migration| migration.version)
        .collect();
    alvos.sort_unstable_by(|a, b| b.cmp(a));
    alvos
}

/// Relatório de um comando que tomou o lock; esses comandos não devolvem achado.
fn report(
    applied: Vec<Versao>,
    skipped: usize,
    pending: usize,
    lock_wait: Duration,
    inicio: Instant,
) -> Relatorio {
    Relatorio {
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
    set: &ConjuntoMigracoes,
    check: bool,
    log: &L,
    inicio: Instant,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico,
    L: Eventos + ?Sized,
{
    let applied = backend.applied().await.map_err(ErroMigracao::Historico)?;
    let plano = plano::plan(set, &applied);
    let findings = match &plano {
        Plano::Desvio(findings) => findings.clone(),
        Plano::Apply(_) | Plano::UpToDate => Vec::new(),
    };
    let pending = pending_count(set, &applied, &plano);
    if check && !findings.is_empty() {
        return Err(ErroMigracao::Desvio(findings));
    }
    let report = Relatorio {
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
    set: &ConjuntoMigracoes,
    log: &L,
    inicio: Instant,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    L: Eventos + ?Sized,
{
    let lock = take_lock(backend).await?;
    let (applied, plano) = inspect(backend, set).await?;
    let versions = match plano {
        Plano::Desvio(findings) => return Err(ErroMigracao::Desvio(findings)),
        Plano::UpToDate => Vec::new(),
        Plano::Apply(versions) => versions,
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
    set: &ConjuntoMigracoes,
    to: Alvo,
    log: &L,
    inicio: Instant,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    L: Eventos + ?Sized,
{
    let lock = take_lock(backend).await?;
    let (applied, plano) = inspect(backend, set).await?;
    if let Plano::Desvio(findings) = plano {
        return Err(ErroMigracao::Desvio(findings));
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
    set: &ConjuntoMigracoes,
    applied: &[crate::migracao::serie::aplicada::MigracaoAplicada],
    plano: &Plano,
) -> usize {
    match plano {
        Plano::UpToDate => 0,
        Plano::Apply(versions) => versions.len(),
        Plano::Desvio(_) => set.len().saturating_sub(applied.len()),
    }
}
