//! Execução de um arquivo: `up`/`down`, registro e commit em transação própria.

use crate::migracao::aplicacao::eventos::Log;
use crate::migracao::erro::MigrateError;
use crate::migracao::porta::unidade_de_trabalho::MigrationTxn;
use crate::migracao::porta::unidade_de_trabalho::SqlError;
use crate::migracao::porta::MigrationExecutor;
use crate::migracao::serie::conjunto::{Entry, MigrationSet, SetError};
use crate::migracao::serie::versao::{Slug, Version};
use std::time::Instant;

pub(super) fn sql_error<L>(log: &L, version: Version, slug: &Slug, source: SqlError) -> MigrateError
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
pub(super) async fn apply_one<B, L>(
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
pub(super) async fn undo_one<B, L>(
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
