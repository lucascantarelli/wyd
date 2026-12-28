//! Execução da `UnitOfWork` em uma única transação PostgreSQL.

mod bau;
mod comercio;
mod operacoes;
mod posicao;
mod quest;
mod recompensa;
mod vida;

use super::erros::{confirmar_commit, map_erro_sql};
use super::mapeamento::sessao_para_snapshot;
use crate::adaptador::postgres::sessao;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use wyd_core::modelo::sessao::{CommitReceipt, SessionSnapshot, UnitOfWork};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Aplica as operações na ordem, lê o estado final da última sessão afetada e
/// commita; qualquer falha antes do commit desfaz a unidade inteira.
pub(super) async fn executar(
    pool: &PgPool,
    unidade: UnitOfWork,
) -> Result<CommitReceipt, StoreError> {
    let mut tx = abrir(pool).await?;
    let resultado = aplicar_todas(&mut tx, &unidade).await;
    let sessao_final = match resultado {
        Ok(sessao_final) => sessao_final,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(erro);
        }
    };
    let recibo = CommitReceipt::from(sessao_final);
    confirmar_commit(tx.commit().await)?;
    Ok(recibo)
}

async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, StoreError> {
    let mut tx = pool.begin().await.map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    Ok(tx)
}

async fn aplicar_todas(
    tx: &mut Transaction<'_, Postgres>,
    unidade: &UnitOfWork,
) -> Result<SessionSnapshot, StoreError> {
    let mut alvo = None;
    for operacao in unidade.operacoes() {
        alvo = Some(operacoes::aplicar(&mut *tx, operacao).await?);
    }
    let session_id = alvo.ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    sessao_final(&mut *tx, session_id).await
}

async fn sessao_final(
    conn: &mut PgConnection,
    session_id: i64,
) -> Result<SessionSnapshot, StoreError> {
    let row = sessao::session_load(conn, session_id)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    match row {
        Some(row) => sessao_para_snapshot(row),
        None => Err(StoreError::NotFound),
    }
}
