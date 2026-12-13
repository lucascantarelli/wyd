//! Prazo e tradução de erro das rotas do portal.
//!
//! Toda chamada ao `wyd_db` passa por aqui: `2 s` de deadline e erro já no vocabulário da borda.

use super::PRAZO_TRANSACAO;
use crate::dominio::portal::erro::ErroPortal;
use std::future::Future;
use tokio::time::timeout;
use wyd_db::porta::portal::ErroPortalSql;

/// Roda o futuro dentro do prazo e traduz o erro do SQL.
pub(crate) async fn com_prazo<T, F>(futuro: F) -> Result<T, ErroPortal>
where
    F: Future<Output = Result<T, ErroPortalSql>>,
{
    match timeout(PRAZO_TRANSACAO, futuro).await {
        Ok(Ok(valor)) => Ok(valor),
        Ok(Err(erro)) => Err(ErroPortal::de_sql(erro)),
        Err(_) => Err(ErroPortal::Indisponivel),
    }
}
