//! Orquestração do runner: preflight → lock → prepare → plano → execução.
//!
//! A entrada (`run`/`run_com`) e o preflight ficam aqui; a execução de um arquivo
//! (upsert, registro, rollback) em `execucao`; os comandos `status`/`apply`/`down`
//! em `comandos`; os testes em `testes`.

mod comandos;
mod execucao;
#[cfg(test)]
mod testes;

use crate::migracao::aplicacao::eventos::{Log, SemLog};
use crate::migracao::configuracao::{EXPECTED_ROLE, LOCK_TIMEOUT_DEFAULT, SERVER_MAJOR};
use crate::migracao::erro::{ConnectError, MigrateError};
use crate::migracao::porta::{AdvisoryLock, Ledger, LockError, MigrationExecutor, Source};
use crate::migracao::serie::aplicada::AppliedMigration;
use crate::migracao::serie::arquivo::{FileError, NameReason};
use crate::migracao::serie::conjunto::{MigrationSet, SetError};
use crate::migracao::serie::plano::{self, Plan};
use crate::migracao::{Command, Report};
use std::time::{Duration, Instant};

/// Executa um comando do runner sem emitir eventos.
pub async fn run<B, S>(command: Command, backend: &B, source: &S) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    S: Source,
{
    run_com(command, backend, source, &SemLog).await
}

/// Executa um comando do runner emitindo eventos tipados em `log`.
pub async fn run_com<B, S, L>(
    command: Command,
    backend: &B,
    source: &S,
    log: &L,
) -> Result<Report, MigrateError>
where
    B: Ledger + MigrationExecutor + AdvisoryLock,
    S: Source,
    L: Log + ?Sized,
{
    let inicio = Instant::now();
    let files = source.load().await.map_err(MigrateError::Source)?;
    let pairs = to_pairs(files)?;
    let set = MigrationSet::build(pairs).map_err(MigrateError::SetInvalid)?;

    let info = backend.server_info().await.map_err(|source| {
        MigrateError::Connect(ConnectError::Pool {
            detail: source.to_string(),
        })
    })?;
    preflight(backend, &info)?;

    match command {
        Command::Status { check } => comandos::status(backend, &set, check, log, inicio).await,
        Command::Apply { dry_run: true } => {
            comandos::status(backend, &set, false, log, inicio).await
        }
        Command::Apply { dry_run: false } => comandos::apply(backend, &set, log, inicio).await,
        Command::Down { to } => comandos::down(backend, &set, to, log, inicio).await,
    }
}

/// Lock de sessão tomado, com o tempo que ele esperou.
pub(super) struct Locked {
    pub(super) wait: Duration,
}

fn lock_error(source: LockError) -> MigrateError {
    match source {
        LockError::Busy { waited } => MigrateError::LockBusy { waited },
        LockError::Query { detail } => MigrateError::Connect(ConnectError::Pool { detail }),
    }
}

/// Toma o lock de sessão e devolve quanto ele esperou.
pub(super) async fn take_lock<B>(backend: &B) -> Result<Locked, MigrateError>
where
    B: AdvisoryLock,
{
    let inicio = Instant::now();
    backend
        .acquire(LOCK_TIMEOUT_DEFAULT)
        .await
        .map_err(lock_error)?;
    Ok(Locked {
        wait: inicio.elapsed(),
    })
}

/// Prepara o ledger, lê o que está aplicado e calcula o plano, já com o lock na mão.
pub(super) async fn inspect<B>(
    backend: &B,
    set: &MigrationSet,
) -> Result<(Vec<AppliedMigration>, Plan), MigrateError>
where
    B: Ledger + MigrationExecutor,
{
    backend.prepare().await.map_err(MigrateError::Ledger)?;
    let applied = backend.applied().await.map_err(MigrateError::Ledger)?;
    let plano = plano::plan(set, &applied);
    Ok((applied, plano))
}

fn to_pairs(
    files: Vec<crate::migracao::porta::fonte::LoadedFile>,
) -> Result<Vec<(String, String)>, MigrateError> {
    files
        .into_iter()
        .map(|file| {
            let stem = file
                .path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_owned)
                .ok_or_else(|| {
                    let file_name = file.path.display().to_string();
                    MigrateError::SetInvalid(SetError::File {
                        file_name: file_name.clone(),
                        source: FileError::BadName {
                            stem: file_name,
                            reason: NameReason::NoSeparator,
                        },
                    })
                })?;
            Ok((stem, file.content))
        })
        .collect()
}

fn preflight<B>(backend: &B, info: &crate::migracao::porta::ServerInfo) -> Result<(), MigrateError>
where
    B: MigrationExecutor,
{
    if info.current_user != EXPECTED_ROLE && !backend.allows_superuser() {
        return Err(MigrateError::WrongRole {
            found: info.current_user.clone(),
            expected: EXPECTED_ROLE,
        });
    }
    let major = info.server_version_num / 10_000;
    if major != i32::from(SERVER_MAJOR) {
        return Err(MigrateError::WrongServer {
            found: info.server_version_num.to_string(),
            expected: SERVER_MAJOR,
        });
    }
    Ok(())
}
