//! Adapter PostgreSQL do runner: ledger, transação, preflight e lock.

use crate::migracao::configuracao::ConfiguracaoMigracao;
use crate::migracao::erro::ConnectError;
use crate::migracao::porta::historico::{ErroHistorico, Historico};
use crate::migracao::porta::trava::{ErroTrava, Trava, MIGRATION_LOCK_KEY};
use crate::migracao::porta::unidade_de_trabalho::{
    ErroSql, EstadoServidor, ExecutorMigracao, TransacaoMigracao,
};
use crate::migracao::serie::aplicada::MigracaoAplicada;
use crate::migracao::serie::arquivo::MigracaoArquivo;
use crate::migracao::serie::soma_verificacao::SomaVerificacao;
use crate::migracao::serie::sql::Sql;
use crate::migracao::serie::versao::{Slug, Versao};
use sqlx::postgres::{PgDatabaseError, PgErrorPosition, PgPoolOptions};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::str::FromStr;
use std::time::Duration;
use tokio::sync::Mutex;

mod ledger;
use ledger::{ledger_exists, validate_ledger_shape, LEDGER_DDL};

/// Pool de execução, pool dedicado ao lock e o lock mantido pela sessão.
pub struct AdaptadorPostgres {
    pool: PgPool,
    lock_pool: PgPool,
    lock_held: Mutex<Option<sqlx::pool::PoolConnection<Postgres>>>,
    allow_superuser: bool,
}

impl AdaptadorPostgres {
    /// Abre os dois pools a partir da configuração.
    pub async fn from_config(config: &ConfiguracaoMigracao) -> Result<Self, ConnectError> {
        let pool = abrir_pool(config).await?;
        let lock_pool = abrir_pool(config).await?;
        Ok(Self {
            pool,
            lock_pool,
            lock_held: Mutex::new(None),
            allow_superuser: config.allow_superuser(),
        })
    }

    /// Fecha os pools; útil para o chamador liberar recursos.
    ///
    /// A conexão que mantém o advisory lock precisa voltar ao pool antes do `close`: com
    /// `max_connections(1)`, fechar o `lock_pool` com ela ainda presa esperaria para sempre.
    pub async fn close(self) {
        drop(self.lock_held.lock().await.take());
        self.pool.close().await;
        self.lock_pool.close().await;
    }
}

async fn abrir_pool(config: &ConfiguracaoMigracao) -> Result<PgPool, ConnectError> {
    PgPoolOptions::new()
        .max_connections(1)
        .connect(config.dsn().as_str())
        .await
        .map_err(|error| {
            ConnectError::driver_message(format!("não foi possível abrir o pool: {error}"))
        })
}

impl Historico for AdaptadorPostgres {
    async fn applied(&self) -> Result<Vec<MigracaoAplicada>, ErroHistorico> {
        if !ledger_exists(&self.pool).await? {
            return Ok(Vec::new());
        }
        validate_ledger_shape(&self.pool).await?;
        let rows = sqlx::query(
            "SELECT version, slug, checksum FROM public.schema_migrations ORDER BY version",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(query_error)?;

        let mut applied = Vec::with_capacity(rows.len());
        for row in rows {
            let version_raw: i32 = row.try_get("version").map_err(row_shape)?;
            let version_u32 =
                u32::try_from(version_raw).map_err(|_| helpers::shape("version fora de u32"))?;
            let version =
                Versao::new(version_u32).map_err(|error| helpers::shape(&error.to_string()))?;
            let slug_raw: String = row.try_get("slug").map_err(row_shape)?;
            let slug =
                Slug::from_str(&slug_raw).map_err(|error| helpers::shape(&error.to_string()))?;
            let checksum_raw: String = row.try_get("checksum").map_err(row_shape)?;
            let checksum = SomaVerificacao::from_str(&checksum_raw)
                .map_err(|error| helpers::shape(&error.to_string()))?;
            applied.push(MigracaoAplicada {
                version,
                slug,
                checksum,
            });
        }
        Ok(applied)
    }
}

impl ExecutorMigracao for AdaptadorPostgres {
    type Txn = PgTxn;

    async fn prepare(&self) -> Result<(), ErroHistorico> {
        if !ledger_exists(&self.pool).await? {
            sqlx::raw_sql(LEDGER_DDL)
                .execute(&self.pool)
                .await
                .map_err(query_error)?;
            return Ok(());
        }
        validate_ledger_shape(&self.pool).await
    }

    async fn begin(&self) -> Result<Self::Txn, ErroSql> {
        let mut tx = self.pool.begin().await.map_err(sql_error)?;
        sqlx::query("SET LOCAL search_path = ''")
            .execute(&mut *tx)
            .await
            .map_err(sql_error)?;
        Ok(PgTxn { tx })
    }

    async fn server_info(&self) -> Result<EstadoServidor, ErroSql> {
        let row =
            sqlx::query("SELECT current_user::text, current_setting('server_version_num')::int")
                .fetch_one(&self.pool)
                .await
                .map_err(sql_error)?;
        let current_user: String = row.try_get(0).map_err(row_sql_error)?;
        let server_version_num: i32 = row.try_get(1).map_err(row_sql_error)?;
        Ok(EstadoServidor {
            current_user,
            server_version_num,
        })
    }

    fn allows_superuser(&self) -> bool {
        self.allow_superuser
    }
}

impl Trava for AdaptadorPostgres {
    async fn acquire(&self, timeout: Duration) -> Result<(), ErroTrava> {
        let mut conn = self.lock_pool.acquire().await.map_err(lock_error)?;
        let millis = timeout.as_millis().min(i64::MAX as u128) as i64;
        sqlx::query("SELECT set_config('lock_timeout', $1, false)")
            .bind(format!("{millis}ms"))
            .execute(&mut *conn)
            .await
            .map_err(lock_error)?;
        sqlx::query("SELECT pg_advisory_lock($1)")
            .bind(MIGRATION_LOCK_KEY)
            .execute(&mut *conn)
            .await
            .map_err(|error| {
                if error
                    .as_database_error()
                    .and_then(|db| db.code())
                    .is_some_and(|code| code == "55P03")
                {
                    ErroTrava::Busy { waited: timeout }
                } else {
                    helpers::lock_error(error)
                }
            })?;
        *self.lock_held.lock().await = Some(conn);
        Ok(())
    }
}

/// Transação de um arquivo; sem `commit`, `Drop` faz rollback via `sqlx`.
pub struct PgTxn {
    tx: Transaction<'static, Postgres>,
}

impl TransacaoMigracao for PgTxn {
    async fn executar(&mut self, sql: &Sql) -> Result<(), ErroSql> {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.as_ref()))
            .execute(&mut *self.tx)
            .await
            .map(|_| ())
            .map_err(sql_error)
    }

    async fn record(
        &mut self,
        migration: &MigracaoArquivo,
        checksum: SomaVerificacao,
    ) -> Result<(), ErroSql> {
        sqlx::query(
            "INSERT INTO public.schema_migrations (version, slug, checksum) VALUES ($1, $2, $3)",
        )
        .bind(migration.version.get() as i32)
        .bind(migration.slug.as_str())
        .bind(checksum.to_string())
        .execute(&mut *self.tx)
        .await
        .map(|_| ())
        .map_err(sql_error)
    }

    async fn forget(&mut self, version: Versao) -> Result<(), ErroSql> {
        sqlx::query("DELETE FROM public.schema_migrations WHERE version = $1")
            .bind(version.get() as i32)
            .execute(&mut *self.tx)
            .await
            .map(|_| ())
            .map_err(sql_error)
    }

    async fn commit(self) -> Result<(), ErroSql> {
        self.tx.commit().await.map_err(sql_error)
    }
}

mod helpers;
pub(crate) use helpers::*;
