//! Apoio comum das operações de economia: tradução de erro SQL e hash do corpo.

use super::ErroEconomiaDb;

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

pub(super) fn map_sql(e: &sqlx::Error) -> ErroEconomiaDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroEconomiaDb::BancoIndisponivel,
        Some("23514") => ErroEconomiaDb::RegraViolacao,
        Some("55P03") => ErroEconomiaDb::IdempotenciaEmExecucao,
        _ => ErroEconomiaDb::ErroInterno,
    }
}

pub(super) fn hash_canonico(corpo: &str) -> String {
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
