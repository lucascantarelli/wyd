//! Orquestração do runner: preflight → lock → prepare → plano → execução.
//!
//! A entrada (`executar`/`run_com`) e o preflight ficam aqui; a execução de um arquivo
//! (upsert, registro, rollback) em `execucao`; os comandos `status`/`apply`/`down`
//! em `comandos`; os testes em `testes`.

mod comandos;
mod execucao;
#[cfg(test)]
mod testes;

use crate::migracao::aplicacao::eventos::{Eventos, SemEventos};
use crate::migracao::configuracao::{EXPECTED_ROLE, LOCK_TIMEOUT_DEFAULT, SERVER_MAJOR};
use crate::migracao::erro::{ConnectError, ErroMigracao};
use crate::migracao::porta::{ErroTrava, ExecutorMigracao, Fonte, Historico, Trava};
use crate::migracao::serie::aplicada::MigracaoAplicada;
use crate::migracao::serie::arquivo::{FileError, NameReason};
use crate::migracao::serie::conjunto::{ConjuntoMigracoes, ErroConjunto};
use crate::migracao::serie::plano::{self, Plano};
use crate::migracao::{Comando, Relatorio};
use std::time::{Duration, Instant};

/// Executa um comando do runner sem emitir eventos.
pub async fn executar<B, S>(
    command: Comando,
    backend: &B,
    source: &S,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    S: Fonte,
{
    run_com(command, backend, source, &SemEventos).await
}

/// Executa um comando do runner emitindo eventos tipados em `log`.
pub async fn run_com<B, S, L>(
    command: Comando,
    backend: &B,
    source: &S,
    log: &L,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    S: Fonte,
    L: Eventos + ?Sized,
{
    let inicio = Instant::now();
    let files = source.load().await.map_err(ErroMigracao::Fonte)?;
    let pairs = to_pairs(files)?;
    let set = ConjuntoMigracoes::build(pairs).map_err(ErroMigracao::SetInvalid)?;

    let info = backend.server_info().await.map_err(|source| {
        ErroMigracao::Connect(ConnectError::Pool {
            detail: source.to_string(),
        })
    })?;
    preflight(backend, &info)?;

    match command {
        Comando::Situacao { check } => comandos::status(backend, &set, check, log, inicio).await,
        Comando::Aplicar { dry_run: true } => {
            comandos::status(backend, &set, false, log, inicio).await
        }
        Comando::Aplicar { dry_run: false } => comandos::apply(backend, &set, log, inicio).await,
        Comando::Reverter { to } => comandos::down(backend, &set, to, log, inicio).await,
    }
}

/// Lock de sessão tomado, com o tempo que ele esperou.
pub(super) struct Locked {
    pub(super) wait: Duration,
}

fn lock_error(source: ErroTrava) -> ErroMigracao {
    match source {
        ErroTrava::Busy { waited } => ErroMigracao::LockBusy { waited },
        ErroTrava::Query { detail } => ErroMigracao::Connect(ConnectError::Pool { detail }),
    }
}

/// Toma o lock de sessão e devolve quanto ele esperou.
pub(super) async fn take_lock<B>(backend: &B) -> Result<Locked, ErroMigracao>
where
    B: Trava,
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
    set: &ConjuntoMigracoes,
) -> Result<(Vec<MigracaoAplicada>, Plano), ErroMigracao>
where
    B: Historico + ExecutorMigracao,
{
    backend.prepare().await.map_err(ErroMigracao::Historico)?;
    let applied = backend.applied().await.map_err(ErroMigracao::Historico)?;
    let plano = plano::plan(set, &applied);
    Ok((applied, plano))
}

fn to_pairs(
    files: Vec<crate::migracao::porta::fonte::ArquivoCarregado>,
) -> Result<Vec<(String, String)>, ErroMigracao> {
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
                    ErroMigracao::SetInvalid(ErroConjunto::File {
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

fn preflight<B>(
    backend: &B,
    info: &crate::migracao::porta::EstadoServidor,
) -> Result<(), ErroMigracao>
where
    B: ExecutorMigracao,
{
    if info.current_user != EXPECTED_ROLE && !backend.allows_superuser() {
        return Err(ErroMigracao::WrongRole {
            found: info.current_user.clone(),
            expected: EXPECTED_ROLE,
        });
    }
    let major = info.server_version_num / 10_000;
    if major != i32::from(SERVER_MAJOR) {
        return Err(ErroMigracao::WrongServer {
            found: info.server_version_num.to_string(),
            expected: SERVER_MAJOR,
        });
    }
    Ok(())
}
