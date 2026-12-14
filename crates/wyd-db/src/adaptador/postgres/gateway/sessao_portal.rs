//! Sessão revogável do portal (`G3`): `portal.person_session` pelo gateway.
//!
//! O portal guarda só a assinatura do cookie; o registro vivo — hash do `jti`, IP, agente, validade
//! e revogação — mora no banco e é lido pelo `wyd-admin`. A leitura devolve a sessão viva e renova
//! `last_seen_at` no máximo a cada cinco minutos.

use crate::adaptador::postgres::sessao_portal as sql;
use crate::erro::ErroRepositorio;
use sqlx::PgPool;

/// Sessão viva devolvida ao portal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoPortal {
    /// Identificador da linha de `portal.person_session`.
    pub id: i64,
    /// Pessoa dona da sessão.
    pub person_id: i64,
    /// E-mail da pessoa.
    pub email: String,
    /// Papel da pessoa (`member`, `moderator` ou `admin`).
    pub papel: String,
    /// Nome de exibição; ausente quando o perfil não existe.
    pub display_name: Option<String>,
    /// Validade em RFC 3339 UTC.
    pub expires_at: String,
}

/// Linha da lista de sessões vivas de uma pessoa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoListada {
    /// Identificador da sessão.
    pub id: i64,
    /// Instante de abertura em RFC 3339 UTC.
    pub created_at: String,
    /// Último sinal em RFC 3339 UTC.
    pub last_seen_at: String,
    /// Validade em RFC 3339 UTC.
    pub expires_at: String,
    /// Agente do navegador, quando o login o informou.
    pub user_agent: Option<String>,
}

/// Cria a sessão do login e devolve o identificador.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn criar(
    pool: &PgPool,
    person_id: i64,
    token_hash: &str,
    ip: Option<&str>,
    user_agent: &str,
    expires_at: &str,
) -> Result<i64, ErroRepositorio> {
    sql::inserir(pool, person_id, token_hash, ip, user_agent, expires_at)
        .await
        .map_err(ErroRepositorio::driver)
}

/// Lê a sessão viva pelo hash do token e renova o último sinal.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn ler(pool: &PgPool, token_hash: &str) -> Result<Option<SessaoPortal>, ErroRepositorio> {
    let Some((id, person_id, email, papel, display_name, expires_at)) = sql::ler(pool, token_hash)
        .await
        .map_err(ErroRepositorio::driver)?
    else {
        return Ok(None);
    };
    sql::tocar(pool, id)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(Some(SessaoPortal {
        id,
        person_id,
        email,
        papel,
        display_name,
        expires_at,
    }))
}

/// Revoga pelo hash do token; devolve se havia sessão viva.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn revogar_hash(pool: &PgPool, token_hash: &str) -> Result<bool, ErroRepositorio> {
    let linhas = sql::revogar_hash(pool, token_hash)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(linhas == 1)
}

/// Lista as sessões vivas da pessoa.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn listar(pool: &PgPool, person_id: i64) -> Result<Vec<SessaoListada>, ErroRepositorio> {
    let linhas = sql::listar(pool, person_id)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(linhas
        .into_iter()
        .map(
            |(id, created_at, last_seen_at, expires_at, user_agent)| SessaoListada {
                id,
                created_at,
                last_seen_at,
                expires_at,
                user_agent,
            },
        )
        .collect())
}

/// Revoga uma sessão da pessoa; `false` quando ela não existe ou já caiu.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn revogar(
    pool: &PgPool,
    person_id: i64,
    session_id: i64,
) -> Result<bool, ErroRepositorio> {
    let linhas = sql::revogar(pool, person_id, session_id)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(linhas == 1)
}

/// Revoga todas as sessões vivas da pessoa e devolve quantas caíram.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn revogar_todas(pool: &PgPool, person_id: i64) -> Result<u64, ErroRepositorio> {
    sql::revogar_todas(pool, person_id)
        .await
        .map_err(ErroRepositorio::driver)
}
