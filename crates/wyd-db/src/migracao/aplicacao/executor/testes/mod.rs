//! Testes do runner: fixtures compartilhadas e casos por comando.
//!
//! As fixtures (fonte estática e backend falso) ficam aqui; os casos de
//! `status`/`apply`/`down`, em `execucao`; os de log, em `log`.

mod execucao;
mod log;

use super::*;
use crate::migracao::porta::fonte::LoadedFile;
use crate::migracao::porta::{LockError, MigrationTxn, ServerInfo, SqlError};
use crate::migracao::serie::soma_verificacao::Checksum;
use crate::migracao::serie::versao::{Slug, Version};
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
    async fn applied(&self) -> Result<Vec<AppliedMigration>, crate::migracao::porta::LedgerError> {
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
    async fn run(&mut self, _sql: &crate::migracao::serie::sql::Sql) -> Result<(), SqlError> {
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
