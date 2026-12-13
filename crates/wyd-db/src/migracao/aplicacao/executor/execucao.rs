//! Execução de um arquivo: `up`/`down`, registro e commit em transação própria.

use crate::migracao::aplicacao::eventos::Eventos;
use crate::migracao::erro::ErroMigracao;
use crate::migracao::porta::unidade_de_trabalho::ErroSql;
use crate::migracao::porta::unidade_de_trabalho::TransacaoMigracao;
use crate::migracao::porta::ExecutorMigracao;
use crate::migracao::serie::conjunto::{ConjuntoMigracoes, Entrada, ErroConjunto};
use crate::migracao::serie::versao::{Slug, Versao};
use std::time::Instant;

pub(super) fn sql_error<L>(log: &L, version: Versao, slug: &Slug, source: ErroSql) -> ErroMigracao
where
    L: Eventos + ?Sized,
{
    log.erro(version, slug);
    ErroMigracao::Sql {
        version,
        slug: slug.clone(),
        source,
    }
}

/// Entrada da série para uma versão; ausência é erro de contiguidade.
fn entry_of(set: &ConjuntoMigracoes, version: Versao) -> Result<&Entrada, ErroMigracao> {
    set.get(version).ok_or_else(|| {
        ErroMigracao::SetInvalid(ErroConjunto::NotContiguous {
            expected: version.get(),
            found: version.get(),
        })
    })
}

/// Abre a transação de uma migração; a falha vira `Sql` com o log do arquivo.
async fn begin<B, L>(
    backend: &B,
    version: Versao,
    slug: &Slug,
    log: &L,
) -> Result<B::Txn, ErroMigracao>
where
    B: ExecutorMigracao,
    L: Eventos + ?Sized,
{
    backend
        .begin()
        .await
        .map_err(|source| sql_error(log, version, slug, source))
}

/// Aplica uma migração em transação própria: `up`, registro e commit.
pub(super) async fn apply_one<B, L>(
    backend: &B,
    set: &ConjuntoMigracoes,
    version: Versao,
    log: &L,
) -> Result<(), ErroMigracao>
where
    B: ExecutorMigracao,
    L: Eventos + ?Sized,
{
    let entry = entry_of(set, version)?;
    let inicio = Instant::now();
    let mut txn = begin(backend, version, &entry.raw.slug, log).await?;
    txn.executar(&entry.raw.up)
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
    set: &ConjuntoMigracoes,
    version: Versao,
    log: &L,
) -> Result<(), ErroMigracao>
where
    B: ExecutorMigracao,
    L: Eventos + ?Sized,
{
    let entry = entry_of(set, version)?;
    let mut txn = begin(backend, version, &entry.raw.slug, log).await?;
    txn.executar(&entry.raw.down)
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
