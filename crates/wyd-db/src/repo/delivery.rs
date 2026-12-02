//! Dreno de `ops.delivery_queue` em transações curtas.
//!
//! Página dona: `planejamento-1.0.0/wyd-db/src/repo/delivery.md`. A linha é reivindicada antes do
//! efeito (`M25`) e fechada depois dele; falha de regra fecha como `failed` sem deixar efeito parcial.
//! O dreno não escreve `portal` nem `ops.idempotency_record`.

use super::grants::{self, GrantError};
use super::pg;
use super::RepoError;
use sqlx::PgPool;

/// Resultado de uma passagem do dreno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainReport {
    /// Linhas aplicadas nesta passagem.
    pub applied: u32,
    /// Linhas fechadas como `failed` nesta passagem.
    pub failed: u32,
}

/// Drena até `limit` linhas `pending`, em ordem de `id`.
///
/// # Errors
///
/// [`RepoError::Unavailable`] quando o driver ou a conexão falham; a transação da linha corrente
/// não commita.
pub async fn drain(pool: &PgPool, limit: usize) -> Result<DrainReport, RepoError> {
    let mut report = DrainReport {
        applied: 0,
        failed: 0,
    };
    for _ in 0..limit {
        let mut tx = pool.begin().await.map_err(RepoError::driver)?;
        let Some(row) = pg::delivery_claim_next(&mut tx)
            .await
            .map_err(RepoError::driver)?
        else {
            tx.commit().await.map_err(RepoError::driver)?;
            break;
        };
        let claimed = pg::delivery_claim_by_key(&mut tx, row.id)
            .await
            .map_err(RepoError::driver)?;
        if claimed.is_none() {
            // Outra sessão fechou a linha entre a leitura e a reivindicação; nada a fazer.
            tx.commit().await.map_err(RepoError::driver)?;
            continue;
        }

        let effect = match grants::effect_from_row(&row) {
            Ok(effect) => effect,
            Err(violation) => {
                pg::delivery_mark_failed(&mut tx, row.id, &violation.to_string())
                    .await
                    .map_err(RepoError::driver)?;
                tx.commit().await.map_err(RepoError::driver)?;
                report.failed += 1;
                continue;
            }
        };

        match grants::apply_effect(&mut tx, &effect).await {
            Ok(()) => {
                pg::delivery_mark_applied(&mut tx, row.id)
                    .await
                    .map_err(RepoError::driver)?;
                tx.commit().await.map_err(RepoError::driver)?;
                report.applied += 1;
            }
            Err(GrantError::Invalid(violation)) => {
                pg::delivery_mark_failed(&mut tx, row.id, &violation.to_string())
                    .await
                    .map_err(RepoError::driver)?;
                tx.commit().await.map_err(RepoError::driver)?;
                report.failed += 1;
            }
            Err(GrantError::Unavailable { detail }) => {
                return Err(RepoError::Unavailable { detail });
            }
            Err(GrantError::Duplicate { .. }) => {
                // `apply_effect` não produz `Duplicate`; se um dia produzir, a linha não commita.
                return Err(RepoError::Unavailable {
                    detail: "dreno recebeu duplicata inesperada".to_owned(),
                });
            }
        }
    }
    Ok(report)
}

/// Quantas linhas ainda aguardam dreno.
///
/// # Errors
///
/// [`RepoError::Unavailable`] quando o driver ou a conexão falham.
pub async fn pending_count(pool: &PgPool) -> Result<i64, RepoError> {
    let mut conn = pool.acquire().await.map_err(RepoError::driver)?;
    pg::delivery_pending_count(&mut conn)
        .await
        .map_err(RepoError::driver)
}
