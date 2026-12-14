//! Consulta de ação idempotente e sonda de prontidão.
//!
//! A rota do contrato não carrega método/rota-modelo; a consulta usa o chamador
//! fixo `portal` e a chave, pegando a linha mais recente.

use crate::adaptador::postgres::idempotencia as idem;
use sqlx::PgPool;

const CHAMADOR: &str = "portal";

/// Estado de uma ação consultada por `GET /actions/{key}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoAcaoDb {
    /// Ação concluída, com status e corpo gravados.
    Concluida {
        /// Código HTTP da resposta gravada.
        status: u16,
        /// Corpo JSON da resposta gravada.
        corpo: String,
    },
    /// Ação registrada como falha.
    Falha,
}

/// Consulta uma ação concluída ou falha por chave.
pub async fn consultar_acao(
    pool: &PgPool,
    chave: &str,
) -> Result<Option<EstadoAcaoDb>, idem::ErroIdempotenciaSql> {
    let linha = idem::consultar_acao(pool, CHAMADOR, chave).await?;
    Ok(match linha {
        None => None,
        Some((estado, _, _)) if estado == "failed" => Some(EstadoAcaoDb::Falha),
        Some((estado, Some(status), corpo)) if estado == "completed" => {
            Some(EstadoAcaoDb::Concluida {
                status: status as u16,
                corpo: corpo.unwrap_or_else(|| "{}".to_string()),
            })
        }
        Some(_) => None,
    })
}

/// `/ready`: faz um `SELECT` real e devolve `false` se o pool ou o banco falhar.
pub async fn pronto(pool: &PgPool) -> bool {
    let consulta = sqlx::query_scalar::<_, i32>("SELECT 1 FROM ops.idempotency_record LIMIT 0")
        .fetch_optional(pool);
    matches!(
        tokio::time::timeout(crate::porta::conteudo::PRAZO, consulta).await,
        Ok(Ok(_))
    )
}
