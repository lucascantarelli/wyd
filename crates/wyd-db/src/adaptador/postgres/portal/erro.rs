//! Erro do SQL do gateway do portal.
//!
//! O admin precisa distinguir ausência (`404`), conflito (`409`), regra (`400`) e banco fora do ar
//! (`503`). O SQLSTATE do PostgreSQL é o único lugar que sabe disso, então a tradução mora aqui.

/// Falha de uma consulta do gateway do portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPortalSql {
    /// A linha não existe ou já mudou de estado.
    NaoEncontrado,
    /// Chave única ou estado concorrente (`23505`).
    Conflito,
    /// Regra do banco recusou o valor (`23514`, `23503`, `22P02`).
    Regra,
    /// Conexão, pool ou permissão (`42501`, `08*`, `57P01`).
    Indisponivel,
    /// Falha inesperada de consulta.
    Interno,
}

impl ErroPortalSql {
    /// Traduz o erro do driver pelo SQLSTATE.
    #[must_use]
    pub fn de_sql(erro: &sqlx::Error) -> Self {
        let codigo = erro
            .as_database_error()
            .and_then(|falha| falha.code())
            .map(|codigo| codigo.into_owned());
        match codigo.as_deref() {
            Some("23505") => Self::Conflito,
            Some("23503" | "23514" | "22001" | "22P02") => Self::Regra,
            Some("42501" | "08000" | "08003" | "08006" | "08001" | "57P01") => Self::Indisponivel,
            None if matches!(
                erro,
                sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_)
            ) =>
            {
                Self::Indisponivel
            }
            _ => Self::Interno,
        }
    }
}
