use super::ErroModeracaoDb;

pub(crate) fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

pub(crate) fn constraint_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.constraint())
        .map(str::to_string)
}

pub(crate) fn map_sql(e: &sqlx::Error) -> ErroModeracaoDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroModeracaoDb::BancoIndisponivel,
        Some("23503") => ErroModeracaoDb::ContaNaoEncontrada,
        Some("23514") => ErroModeracaoDb::MotivoInvalido,
        Some("55P03") => ErroModeracaoDb::IdempotenciaEmExecucao,
        _ => ErroModeracaoDb::ErroInterno,
    }
}

pub(crate) fn hash_canonico(corpo: &str) -> String {
    crate::adaptador::postgres::resumo::hash_canonico(corpo)
}
