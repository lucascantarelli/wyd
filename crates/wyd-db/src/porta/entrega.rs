//! Dreno de `ops.delivery_queue` em transações curtas.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/repo/delivery.md`. A linha é reivindicada antes do
//! efeito (`M25`) e fechada depois dele; falha de regra fecha como `failed` sem deixar efeito parcial.
//! O dreno não escreve `portal` nem `ops.idempotency_record`.

use crate::adaptador::postgres::concessao as concessao_adapter;
use crate::adaptador::postgres::entrega;
use crate::dominio::concessao::ErroConcessao;
use crate::erro::ErroRepositorio;
use sqlx::PgPool;

/// Resultado de uma passagem do dreno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelatorioDreno {
    /// Linhas aplicadas nesta passagem.
    pub applied: u32,
    /// Linhas fechadas como `failed` nesta passagem.
    pub failed: u32,
}

/// Drena até `limit` linhas `pending`, em ordem de `id`.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham; a transação da linha corrente
/// não commita.
pub async fn drenar(pool: &PgPool, limit: usize) -> Result<RelatorioDreno, ErroRepositorio> {
    let mut report = RelatorioDreno {
        applied: 0,
        failed: 0,
    };
    for _ in 0..limit {
        let mut tx = pool.begin().await.map_err(ErroRepositorio::driver)?;
        let Some(row) = entrega::delivery_claim_next(&mut tx)
            .await
            .map_err(ErroRepositorio::driver)?
        else {
            tx.commit().await.map_err(ErroRepositorio::driver)?;
            break;
        };
        let claimed = entrega::delivery_claim_by_key(&mut tx, row.id)
            .await
            .map_err(ErroRepositorio::driver)?;
        if !claimed {
            // Outra sessão fechou a linha entre a leitura e a reivindicação; nada a fazer.
            tx.commit().await.map_err(ErroRepositorio::driver)?;
            continue;
        }

        let effect = match concessao_adapter::effect_from_row(&row) {
            Ok(effect) => effect,
            Err(violation) => {
                entrega::delivery_mark_failed(&mut tx, row.id, &violation.to_string())
                    .await
                    .map_err(ErroRepositorio::driver)?;
                tx.commit().await.map_err(ErroRepositorio::driver)?;
                report.failed += 1;
                continue;
            }
        };

        match concessao_adapter::apply_effect(&mut tx, &effect).await {
            Ok(()) => {
                entrega::delivery_mark_applied(&mut tx, row.id)
                    .await
                    .map_err(ErroRepositorio::driver)?;
                tx.commit().await.map_err(ErroRepositorio::driver)?;
                report.applied += 1;
            }
            Err(ErroConcessao::Invalid(violation)) => {
                entrega::delivery_mark_failed(&mut tx, row.id, &violation.to_string())
                    .await
                    .map_err(ErroRepositorio::driver)?;
                tx.commit().await.map_err(ErroRepositorio::driver)?;
                report.failed += 1;
            }
            Err(ErroConcessao::Unavailable { detail }) => {
                return Err(ErroRepositorio::Indisponivel { detail });
            }
            Err(ErroConcessao::Duplicate { .. }) => {
                // `apply_effect` não produz `Duplicate`; se um dia produzir, a linha não commita.
                return Err(ErroRepositorio::Indisponivel {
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
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn contar_pendentes(pool: &PgPool) -> Result<i64, ErroRepositorio> {
    let mut conn = pool.acquire().await.map_err(ErroRepositorio::driver)?;
    entrega::delivery_pending_count(&mut conn)
        .await
        .map_err(ErroRepositorio::driver)
}
