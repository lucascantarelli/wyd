//! Testes do runner: fixtures compartilhadas e casos por comando.
//!
//! As fixtures (fonte estática e backend falso) ficam aqui; os casos de
//! `status`/`apply`/`down`, em `execucao`; os de log, em `log`.

mod execucao;
mod log;

use super::*;
use crate::migracao::porta::fonte::ArquivoCarregado;
use crate::migracao::porta::{ErroSql, ErroTrava, EstadoServidor, TransacaoMigracao};
use crate::migracao::serie::soma_verificacao::SomaVerificacao;
use crate::migracao::serie::versao::{Slug, Versao};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

struct StaticSource {
    files: Vec<ArquivoCarregado>,
}

impl Fonte for StaticSource {
    async fn load(&self) -> Result<Vec<ArquivoCarregado>, crate::migracao::porta::ErroFonte> {
        Ok(self.files.clone())
    }
}

fn conteudo(version: u32) -> String {
    format!("-- migrate:up\nSELECT {version};\n-- migrate:down\nSELECT {version};\n")
}

fn arquivo(version: u32, slug: &str) -> ArquivoCarregado {
    ArquivoCarregado {
        path: PathBuf::from(format!("{version:04}_{slug}.sql")),
        content: conteudo(version),
    }
}

fn aplicada(version: u32, slug: &str) -> MigracaoAplicada {
    MigracaoAplicada {
        version: Versao::new(version).expect("versão"),
        slug: Slug::new(slug).expect("slug"),
        checksum: SomaVerificacao::of(conteudo(version).as_bytes()),
    }
}

#[derive(Default)]
struct Estado {
    applied: Vec<MigracaoAplicada>,
    prepared: usize,
    locks: usize,
    begins: usize,
    runs: usize,
    forgets: Vec<Versao>,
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

impl Historico for FakeBackend {
    async fn applied(
        &self,
    ) -> Result<Vec<MigracaoAplicada>, crate::migracao::porta::ErroHistorico> {
        Ok(self.estado().await.applied.clone())
    }
}

impl ExecutorMigracao for FakeBackend {
    type Txn = FakeTxn;

    async fn prepare(&self) -> Result<(), crate::migracao::porta::ErroHistorico> {
        self.estado().await.prepared += 1;
        Ok(())
    }

    async fn begin(&self) -> Result<Self::Txn, ErroSql> {
        self.estado().await.begins += 1;
        Ok(FakeTxn {
            estado: Arc::clone(&self.estado),
            pendente: None,
        })
    }

    async fn server_info(&self) -> Result<EstadoServidor, ErroSql> {
        Ok(EstadoServidor {
            current_user: self.role.clone(),
            server_version_num: self.server_version_num,
        })
    }

    fn allows_superuser(&self) -> bool {
        false
    }
}

impl Trava for FakeBackend {
    async fn acquire(&self, waited: std::time::Duration) -> Result<(), ErroTrava> {
        if self.estado().await.busy {
            return Err(ErroTrava::Busy { waited });
        }
        self.estado().await.locks += 1;
        Ok(())
    }
}

enum Pendente {
    Registrar(MigracaoAplicada),
    Esquecer(Versao),
}

struct FakeTxn {
    estado: Arc<Mutex<Estado>>,
    pendente: Option<Pendente>,
}

impl TransacaoMigracao for FakeTxn {
    async fn executar(&mut self, _sql: &crate::migracao::serie::sql::Sql) -> Result<(), ErroSql> {
        let mut estado = self.estado.lock().await;
        estado.runs += 1;
        if estado.fail_on_run == Some(estado.runs) {
            return Err(ErroSql::Server {
                sqlstate: Some("XX000".to_owned()),
                message: "falha injetada".to_owned(),
            });
        }
        Ok(())
    }

    async fn record(
        &mut self,
        migration: &crate::migracao::serie::arquivo::MigracaoArquivo,
        checksum: SomaVerificacao,
    ) -> Result<(), ErroSql> {
        self.pendente = Some(Pendente::Registrar(MigracaoAplicada {
            version: migration.version,
            slug: migration.slug.clone(),
            checksum,
        }));
        Ok(())
    }

    async fn forget(&mut self, version: Versao) -> Result<(), ErroSql> {
        self.pendente = Some(Pendente::Esquecer(version));
        Ok(())
    }

    async fn commit(self) -> Result<(), ErroSql> {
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
