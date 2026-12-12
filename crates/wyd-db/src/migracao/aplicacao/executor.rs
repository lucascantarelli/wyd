//! Orquestração do runner: preflight → lock → prepare → plano → execução.

use crate::migracao::aplicacao::eventos::{Log, SemLog};
use crate::migracao::configuracao::{EXPECTED_ROLE, LOCK_TIMEOUT_DEFAULT, SERVER_MAJOR};
use crate::migracao::erro::{ConnectError, MigrateError};
use crate::migracao::serie::aplicada::AppliedMigration;
use crate::migracao::serie::arquivo::{FileError, NameReason};
use crate::migracao::serie::plano::{self, Plan};
use crate::migracao::serie::conjunto::{Entry, MigrationSet, SetError};
use crate::migracao::serie::versao::{Slug, Version};
use crate::migracao::porta::unidade_de_trabalho::SqlError;
use crate::migracao::porta::{
    AdvisoryLock, Ledger, LockError, MigrationExecutor, MigrationTxn, Source,
};
use crate::migracao::{Command, DownTo, Report};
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
        Command::Status { check } => status(backend, &set, check, log, inicio).await,
        Command::Apply { dry_run: true } => status(backend, &set, false, log, inicio).await,
        Command::Apply { dry_run: false } => apply(backend, &set, log, inicio).await,
        Command::Down { to } => down(backend, &set, to, log, inicio).await,
    }
}

fn sql_error<L>(log: &L, version: Version, slug: &Slug, source: SqlError) -> MigrateError
where
    L: Log + ?Sized,
{
    log.erro(version, slug);
    MigrateError::Sql {
        version,
        slug: slug.clone(),
        source,
    }
}

/// Lock de sessão tomado, com o tempo que ele esperou.
struct Locked {
    wait: Duration,
}

fn lock_error(source: LockError) -> MigrateError {
    match source {
        LockError::Busy { waited } => MigrateError::LockBusy { waited },
        LockError::Query { detail } => MigrateError::Connect(ConnectError::Pool { detail }),
    }
}

/// Toma o lock de sessão e devolve quanto ele esperou.
async fn take_lock<B>(backend: &B) -> Result<Locked, MigrateError>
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
async fn inspect<B>(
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

/// Entrada da série para uma versão; ausência é erro de contiguidade.
fn entry_of(set: &MigrationSet, version: Version) -> Result<&Entry, MigrateError> {
    set.get(version).ok_or_else(|| {
        MigrateError::SetInvalid(SetError::NotContiguous {
            expected: version.get(),
            found: version.get(),
        })
    })
}

/// Abre a transação de uma migração; a falha vira `Sql` com o log do arquivo.
async fn begin<B, L>(
    backend: &B,
    version: Version,
    slug: &Slug,
    log: &L,
) -> Result<B::Txn, MigrateError>
where
    B: MigrationExecutor,
    L: Log + ?Sized,
{
    backend
        .begin()
        .await
        .map_err(|source| sql_error(log, version, slug, source))
}

/// Aplica uma migração em transação própria: `up`, registro e commit.
async fn apply_one<B, L>(
    backend: &B,
    set: &MigrationSet,
    version: Version,
    log: &L,
) -> Result<(), MigrateError>
where
    B: MigrationExecutor,
    L: Log + ?Sized,
{
    let entry = entry_of(set, version)?;
    let inicio = Instant::now();
    let mut txn = begin(backend, version, &entry.raw.slug, log).await?;
    txn.run(&entry.raw.up)
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    txn.record(&entry.raw, entry.checksum)
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    txn.commit()
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    log.arquivo(version, &entry.raw.slug, inicio.elapsed());
    Ok(())
}

/// Desfaz uma migração em transação própria: `down`, remoção do registro e commit.
async fn undo_one<B, L>(
    backend: &B,
    set: &MigrationSet,
    version: Version,
    log: &L,
) -> Result<(), MigrateError>
where
    B: MigrationExecutor,
    L: Log + ?Sized,
{
    let entry = entry_of(set, version)?;
    let mut txn = begin(backend, version, &entry.raw.slug, log).await?;
    txn.run(&entry.raw.down)
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    txn.forget(version)
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    txn.commit()
        .await
        .map_err(|source| sql_error(log, version, &entry.raw.slug, source))?;
    Ok(())
}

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

async fn status<B, L>(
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

async fn apply<B, L>(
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

async fn down<B, L>(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migracao::aplicacao::eventos::Resumo;
    use crate::migracao::serie::soma_verificacao::Checksum;
    use crate::migracao::serie::versao::{Slug, Version};
    use crate::migracao::porta::fonte::LoadedFile;
    use crate::migracao::porta::{LockError, ServerInfo, SqlError};
    use std::path::PathBuf;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    struct StaticSource {
        files: Vec<LoadedFile>,
    }

    impl Source for StaticSource {
        async fn load(&self) -> Result<Vec<LoadedFile>, crate::migracao::porta::SourceError> {
            Ok(self.files.clone())
        }
    }

    fn conteudo(version: u32) -> String {
        format!("-- migrate:up\nSELECT {version};\n-- migrate:down\nSELECT {version};\n")
    }

    fn arquivo(version: u32, slug: &str) -> LoadedFile {
        LoadedFile {
            path: PathBuf::from(format!("{version:04}_{slug}.sql")),
            content: conteudo(version),
        }
    }

    fn aplicada(version: u32, slug: &str) -> AppliedMigration {
        AppliedMigration {
            version: Version::new(version).expect("versão"),
            slug: Slug::new(slug).expect("slug"),
            checksum: Checksum::of(conteudo(version).as_bytes()),
        }
    }

    #[derive(Default)]
    struct Estado {
        applied: Vec<AppliedMigration>,
        prepared: usize,
        locks: usize,
        begins: usize,
        runs: usize,
        forgets: Vec<Version>,
        fail_on_run: Option<usize>,
        busy: bool,
    }

    struct FakeBackend {
        estado: Arc<Mutex<Estado>>,
        role: String,
        server_version_num: i32,
    }

    impl FakeBackend {
        fn new() -> Self {
            Self {
                estado: Arc::new(Mutex::new(Estado::default())),
                role: EXPECTED_ROLE.to_owned(),
                server_version_num: 170_000,
            }
        }

        async fn estado(&self) -> tokio::sync::MutexGuard<'_, Estado> {
            self.estado.lock().await
        }
    }

    impl Ledger for FakeBackend {
        async fn applied(
            &self,
        ) -> Result<Vec<AppliedMigration>, crate::migracao::porta::LedgerError> {
            Ok(self.estado().await.applied.clone())
        }
    }

    impl MigrationExecutor for FakeBackend {
        type Txn = FakeTxn;

        async fn prepare(&self) -> Result<(), crate::migracao::porta::LedgerError> {
            self.estado().await.prepared += 1;
            Ok(())
        }

        async fn begin(&self) -> Result<Self::Txn, SqlError> {
            self.estado().await.begins += 1;
            Ok(FakeTxn {
                estado: Arc::clone(&self.estado),
                pendente: None,
            })
        }

        async fn server_info(&self) -> Result<ServerInfo, SqlError> {
            Ok(ServerInfo {
                current_user: self.role.clone(),
                server_version_num: self.server_version_num,
            })
        }

        fn allows_superuser(&self) -> bool {
            false
        }
    }

    impl AdvisoryLock for FakeBackend {
        async fn acquire(&self, waited: std::time::Duration) -> Result<(), LockError> {
            if self.estado().await.busy {
                return Err(LockError::Busy { waited });
            }
            self.estado().await.locks += 1;
            Ok(())
        }
    }

    enum Pendente {
        Registrar(AppliedMigration),
        Esquecer(Version),
    }

    struct FakeTxn {
        estado: Arc<Mutex<Estado>>,
        pendente: Option<Pendente>,
    }

    impl MigrationTxn for FakeTxn {
        async fn run(
            &mut self,
            _sql: &crate::migracao::serie::sql::Sql,
        ) -> Result<(), SqlError> {
            let mut estado = self.estado.lock().await;
            estado.runs += 1;
            if estado.fail_on_run == Some(estado.runs) {
                return Err(SqlError::Server {
                    sqlstate: Some("XX000".to_owned()),
                    message: "falha injetada".to_owned(),
                });
            }
            Ok(())
        }

        async fn record(
            &mut self,
            migration: &crate::migracao::serie::arquivo::RawMigration,
            checksum: Checksum,
        ) -> Result<(), SqlError> {
            self.pendente = Some(Pendente::Registrar(AppliedMigration {
                version: migration.version,
                slug: migration.slug.clone(),
                checksum,
            }));
            Ok(())
        }

        async fn forget(&mut self, version: Version) -> Result<(), SqlError> {
            self.pendente = Some(Pendente::Esquecer(version));
            Ok(())
        }

        async fn commit(self) -> Result<(), SqlError> {
            let mut estado = self.estado.lock().await;
            match self.pendente {
                Some(Pendente::Registrar(migration)) => estado.applied.push(migration),
                Some(Pendente::Esquecer(version)) => {
                    estado.applied.retain(|item| item.version != version);
                    estado.forgets.push(version);
                }
                None => {}
            }
            Ok(())
        }
    }

    #[tokio::test]
    async fn status_on_virgin_db_lists_all_pending_without_prepare() {
        let backend = FakeBackend::new();
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let report = run(Command::Status { check: false }, &backend, &source)
            .await
            .expect("status");
        assert_eq!(report.pending, 2);
        assert!(report.applied.is_empty());
        assert_eq!(backend.estado().await.prepared, 0);
    }

    #[tokio::test]
    async fn apply_is_noop_when_up_to_date() {
        let backend = FakeBackend::new();
        backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let report = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect("apply");
        assert!(report.applied.is_empty());
        assert_eq!(report.skipped, 2);
        assert_eq!(report.pending, 0);
        assert_eq!(backend.estado().await.begins, 0);
        assert_eq!(backend.estado().await.prepared, 1);
    }

    #[tokio::test]
    async fn dry_run_lists_plan_without_lock_or_prepare() {
        let backend = FakeBackend::new();
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let report = run(Command::Apply { dry_run: true }, &backend, &source)
            .await
            .expect("dry-run");
        assert_eq!(report.pending, 2);
        assert!(report.applied.is_empty());
        assert_eq!(backend.estado().await.locks, 0);
        assert_eq!(backend.estado().await.prepared, 0);
        assert!(backend.estado().await.applied.is_empty());
    }

    #[tokio::test]
    async fn status_check_fails_with_drift_but_does_not_prepare() {
        let backend = FakeBackend::new();
        let mut alterada = aplicada(1, "um");
        alterada.checksum = Checksum::of(b"outro");
        backend.estado().await.applied = vec![alterada];
        let source = StaticSource {
            files: vec![arquivo(1, "um")],
        };
        let erro = run(Command::Status { check: true }, &backend, &source)
            .await
            .expect_err("check");
        assert!(matches!(erro, MigrateError::Drift(_)));
        assert_eq!(erro.exit_code(), 4);
        assert_eq!(backend.estado().await.prepared, 0);
    }

    #[tokio::test]
    async fn apply_executes_only_pending_in_ascending_order() {
        let backend = FakeBackend::new();
        backend.estado().await.applied = vec![aplicada(1, "um")];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois"), arquivo(3, "tres")],
        };
        let report = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect("apply");
        assert_eq!(
            report.applied,
            vec![Version::new(2).expect("2"), Version::new(3).expect("3")]
        );
        assert_eq!(backend.estado().await.applied.len(), 3);
        assert_eq!(backend.estado().await.begins, 2);
    }

    #[tokio::test]
    async fn drift_blocks_apply_before_any_begin() {
        let backend = FakeBackend::new();
        let mut alterada = aplicada(1, "um");
        alterada.checksum = Checksum::of(b"outro");
        backend.estado().await.applied = vec![alterada];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let erro = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect_err("drift");
        assert!(matches!(erro, MigrateError::Drift(_)));
        assert_eq!(erro.exit_code(), 4);
        assert_eq!(backend.estado().await.begins, 0);
        assert_eq!(backend.estado().await.prepared, 1);
    }

    #[tokio::test]
    async fn down_reverse_order_and_empty() {
        let backend = FakeBackend::new();
        backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let report = run(
            Command::Down {
                to: DownTo::Version(Version::new(1).expect("1")),
            },
            &backend,
            &source,
        )
        .await
        .expect("down até 1");
        assert_eq!(report.applied, vec![Version::new(2).expect("2")]);
        assert_eq!(backend.estado().await.applied.len(), 1);
        assert_eq!(
            backend.estado().await.forgets,
            vec![Version::new(2).expect("2")]
        );
    }

    #[tokio::test]
    async fn down_to_empty_removes_every_applied_row_in_reverse_order() {
        let backend = FakeBackend::new();
        backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let report = run(Command::Down { to: DownTo::Empty }, &backend, &source)
            .await
            .expect("down vazio");
        assert_eq!(
            report.applied,
            vec![Version::new(2).expect("2"), Version::new(1).expect("1")]
        );
        assert_eq!(report.skipped, 0);
        assert_eq!(report.pending, 2);
        assert!(backend.estado().await.applied.is_empty());
    }

    #[tokio::test]
    async fn failure_stops_at_first_error_and_keeps_previous_commit() {
        let backend = FakeBackend::new();
        backend.estado().await.fail_on_run = Some(2);
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois"), arquivo(3, "tres")],
        };
        let erro = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect_err("falha");
        assert!(matches!(erro, MigrateError::Sql { version, .. } if version.get() == 2));
        assert_eq!(backend.estado().await.applied.len(), 1);
        assert_eq!(backend.estado().await.begins, 2);
        assert_eq!(backend.estado().await.runs, 2);
    }

    #[tokio::test]
    async fn wrong_role_and_busy_lock_are_rejected_before_work() {
        let mut backend = FakeBackend::new();
        backend.role = "postgres".to_owned();
        let source = StaticSource {
            files: vec![arquivo(1, "um")],
        };
        let erro = run(Command::Status { check: false }, &backend, &source)
            .await
            .expect_err("papel");
        assert!(matches!(erro, MigrateError::WrongRole { .. }));
        assert_eq!(backend.estado().await.prepared, 0);

        let backend = FakeBackend::new();
        backend.estado().await.busy = true;
        let erro = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect_err("lock");
        assert!(matches!(erro, MigrateError::LockBusy { .. }));
        assert_eq!(erro.exit_code(), 3);
        assert_eq!(backend.estado().await.begins, 0);
    }

    #[derive(Default)]
    struct Eventos {
        arquivos: Vec<(Version, String, std::time::Duration)>,
        erros: Vec<(Version, String)>,
        resumos: Vec<Resumo>,
    }

    struct LogDeTeste {
        eventos: std::sync::Mutex<Eventos>,
    }

    impl LogDeTeste {
        fn new() -> Self {
            Self {
                eventos: std::sync::Mutex::new(Eventos::default()),
            }
        }
    }

    impl Log for LogDeTeste {
        fn arquivo(&self, versao: Version, slug: &Slug, elapsed: std::time::Duration) {
            self.eventos.lock().expect("log").arquivos.push((
                versao,
                slug.as_str().to_owned(),
                elapsed,
            ));
        }

        fn erro(&self, versao: Version, slug: &Slug) {
            self.eventos
                .lock()
                .expect("log")
                .erros
                .push((versao, slug.as_str().to_owned()));
        }

        fn resumo(&self, resumo: &Resumo) {
            self.eventos.lock().expect("log").resumos.push(*resumo);
        }
    }

    #[tokio::test]
    async fn log_emite_um_evento_por_arquivo_e_um_resumo_final() {
        let backend = FakeBackend::new();
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let log = LogDeTeste::new();
        let report = run_com(Command::Apply { dry_run: false }, &backend, &source, &log)
            .await
            .expect("apply");
        let eventos = log.eventos.lock().expect("log");
        assert_eq!(eventos.arquivos.len(), 2, "um evento por arquivo");
        assert_eq!(eventos.arquivos[0].0.get(), 1);
        assert_eq!(eventos.arquivos[0].1, "um");
        assert_eq!(eventos.arquivos[1].0.get(), 2);
        assert_eq!(eventos.arquivos[1].1, "dois");
        assert!(eventos.erros.is_empty());
        assert_eq!(eventos.resumos.len(), 1, "um resumo final");
        let resumo = eventos.resumos[0];
        assert_eq!(resumo.applied, report.applied.len());
        assert_eq!(resumo.drifts.total, 0);
        assert!(resumo.lock_wait.is_some(), "apply toma o lock");
        let evento = format!("{resumo:?}");
        assert!(!evento.contains("SELECT"), "sem SQL");
        assert!(!evento.contains("postgres://"), "sem DSN");
        assert!(!evento.contains("segredo"), "sem senha");
    }

    #[tokio::test]
    async fn status_e_apply_calculam_o_mesmo_drift() {
        let backend = FakeBackend::new();
        let mut alterada = aplicada(1, "um");
        alterada.checksum = Checksum::of(b"outro");
        backend.estado().await.applied = vec![alterada];
        let source = StaticSource {
            files: vec![arquivo(1, "um")],
        };
        let status = run(Command::Status { check: false }, &backend, &source)
            .await
            .expect("status");
        let erro = run(Command::Apply { dry_run: false }, &backend, &source)
            .await
            .expect_err("apply");
        let MigrateError::Drift(findings) = erro else {
            panic!("esperava Drift");
        };
        assert_eq!(status.findings, findings, "mesmo cálculo nos dois comandos");
        assert_eq!(status.drift_counts().total, findings.len());
    }

    #[tokio::test]
    async fn log_de_erro_usa_o_mesmo_identificador_do_display() {
        let backend = FakeBackend::new();
        backend.estado().await.fail_on_run = Some(2);
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let log = LogDeTeste::new();
        let erro = run_com(Command::Apply { dry_run: false }, &backend, &source, &log)
            .await
            .expect_err("falha");
        let eventos = log.eventos.lock().expect("log");
        assert_eq!(eventos.erros.len(), 1);
        assert_eq!(eventos.erros[0].0.get(), 2);
        assert_eq!(eventos.erros[0].1, "dois");
        assert!(eventos.resumos.is_empty(), "falha não emite resumo");
        let texto = erro.to_string();
        assert!(
            texto.contains(&format!("{}_dois", eventos.erros[0].0)),
            "{texto}"
        );
        assert!(!texto.contains("SELECT 2"), "sem SQL: {texto}");
    }

    #[tokio::test]
    async fn status_nao_espera_lock_e_conta_drift_por_tipo() {
        let backend = FakeBackend::new();
        let mut alterada = aplicada(1, "um");
        alterada.checksum = Checksum::of(b"outro");
        backend.estado().await.applied = vec![alterada, aplicada(2, "antigo")];
        let source = StaticSource {
            files: vec![arquivo(1, "um"), arquivo(2, "dois")],
        };
        let log = LogDeTeste::new();
        let report = run_com(Command::Status { check: false }, &backend, &source, &log)
            .await
            .expect("status");
        let counts = report.drift_counts();
        assert_eq!(counts.checksum, 1);
        assert_eq!(counts.slug, 1);
        assert_eq!(counts.missing_file, 0);
        assert_eq!(counts.total, 2);
        assert_eq!(report.lock_wait, None);
        let eventos = log.eventos.lock().expect("log");
        assert_eq!(eventos.resumos.len(), 1);
        assert_eq!(eventos.resumos[0].drifts.total, 2);
        assert!(eventos.resumos[0].lock_wait.is_none());
        assert!(
            !format!("{:?}", eventos.resumos[0]).contains("dois"),
            "resumo não lista arquivos"
        );
    }
}
