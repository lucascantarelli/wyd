//! `load_session`: fotografia da sessão de jogo.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/repo/sessions.md`. É leitura pura: não abre transação
//! longa, não faz join com o personagem e não altera `game.session`.

use crate::adaptador::postgres::sessao;
use crate::erro::ErroRepositorio;
use sqlx::PgPool;

/// Fotografia de `game.session`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetratoSessao {
    /// Identificador da sessão.
    pub session_id: i64,
    /// Conta dona da sessão.
    pub account_id: i64,
    /// Personagem selecionado; nulo enquanto a sessão não escolheu.
    pub character_id: Option<i64>,
    /// Grupo de servidores.
    pub group_id: i16,
    /// Canal do grupo.
    pub channel: i16,
    /// Versão do cliente que abriu a sessão.
    pub client_version: i32,
    /// Instante de abertura em milissegundos.
    pub opened_at_millis: i64,
    /// Instante de liberação em milissegundos.
    pub released_at_millis: Option<i64>,
    /// Motivo da liberação, quando houve.
    pub released_reason: Option<String>,
}

/// Lê a sessão pelo identificador; ausência é `None`.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn carregar(
    pool: &PgPool,
    session_id: i64,
) -> Result<Option<RetratoSessao>, ErroRepositorio> {
    let mut conn = pool.acquire().await.map_err(ErroRepositorio::driver)?;
    let found = sessao::session_load(&mut conn, session_id)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(found.map(|row| RetratoSessao {
        session_id: row.id,
        account_id: row.account_id,
        character_id: row.character_id,
        group_id: row.group_id,
        channel: row.channel,
        client_version: row.client_version,
        opened_at_millis: row.opened_at_millis,
        released_at_millis: row.released_at_millis,
        released_reason: row.released_reason,
    }))
}
