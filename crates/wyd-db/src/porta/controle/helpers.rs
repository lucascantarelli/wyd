use super::ErroControleDb;
use crate::adaptador::postgres::idempotencia as idem;
use sqlx::{PgPool, Postgres, Transaction};

pub(crate) fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

pub(crate) fn map_sql(e: &sqlx::Error) -> ErroControleDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroControleDb::BancoIndisponivel,
        Some("55P03") => ErroControleDb::IdempotenciaEmExecucao,
        _ => ErroControleDb::ErroInterno,
    }
}

pub(crate) fn hash_canonico(corpo: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(corpo.trim().as_bytes());
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

pub(crate) async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, ErroControleDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroControleDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(tx)
}

pub(crate) fn reserva(erro: idem::ErroIdempotenciaSql) -> ErroControleDb {
    match erro {
        idem::ErroIdempotenciaSql::Reusada => ErroControleDb::IdempotenciaReusada,
        idem::ErroIdempotenciaSql::EmExecucao => ErroControleDb::IdempotenciaEmExecucao,
        idem::ErroIdempotenciaSql::BancoIndisponivel => ErroControleDb::BancoIndisponivel,
        idem::ErroIdempotenciaSql::Interno => ErroControleDb::ErroInterno,
    }
}
