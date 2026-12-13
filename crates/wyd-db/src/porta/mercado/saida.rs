//! Devolução e cancelamento da custódia.

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

use super::comum::{
    abrir, bloquear_escrow, fechar, hash_canonico, inserir_no_primeiro_slot_livre, map_sql,
    rota_saida,
};
use super::{
    ErroMercadoDb, MovimentoDb, ResultadoMercadoDb, ACAO_CANCELAMENTO, ACAO_DEVOLUCAO, CHAMADOR,
    METODO,
};

#[allow(clippy::too_many_arguments)]
/// Devolução ao vendedor.
pub async fn devolver(
    pool: &PgPool,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    expected_state: &str,
    reason: &str,
) -> Result<ResultadoMercadoDb<MovimentoDb>, ErroMercadoDb> {
    saida(
        pool,
        escrow_id,
        ator_conta_id,
        trace_id,
        chave,
        corpo_json,
        expected_state,
        rota_saida(Some(reason)),
        Some(reason),
    )
    .await
}

/// Cancelamento do anúncio.
pub async fn cancelar(
    pool: &PgPool,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    expected_state: &str,
) -> Result<ResultadoMercadoDb<MovimentoDb>, ErroMercadoDb> {
    saida(
        pool,
        escrow_id,
        ator_conta_id,
        trace_id,
        chave,
        corpo_json,
        expected_state,
        rota_saida(None),
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn saida(
    pool: &PgPool,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    expected_state: &str,
    rota: &'static str,
    motivo: Option<&str>,
) -> Result<ResultadoMercadoDb<MovimentoDb>, ErroMercadoDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, rota, chave, &body_sha).await {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoMercadoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroMercadoDb::ErroInterno);
        }
    }

    let resultado = persistir_saida(
        &mut tx,
        escrow_id,
        ator_conta_id,
        trace_id,
        expected_state,
        motivo,
    )
    .await;
    fechar(tx, resultado, rota, chave).await
}

async fn persistir_saida(
    tx: &mut Transaction<'_, Postgres>,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    expected_state: &str,
    motivo: Option<&str>,
) -> Result<MovimentoDb, ErroMercadoDb> {
    let escrow = bloquear_escrow(tx, escrow_id, expected_state).await?;

    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(escrow.origem_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| map_sql(&e))?;
    let conta = conta.ok_or(ErroMercadoDb::PersonagemNaoEncontrado)?;
    if conta != ator_conta_id {
        return Err(ErroMercadoDb::ContaDivergente);
    }

    let slot = inserir_no_primeiro_slot_livre(tx, escrow.origem_id, escrow.retrato).await?;
    let atualizadas = sqlx::query(
        "UPDATE game.market_escrow
            SET state = 'devolvido', closed_at = now()
          WHERE id = $1 AND state = 'retido'",
    )
    .bind(escrow_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?
    .rows_affected();
    if atualizadas != 1 {
        return Err(ErroMercadoDb::EstadoCustodia);
    }

    let (action, detalhe) = match motivo {
        Some(reason) => (
            ACAO_DEVOLUCAO,
            json!({
                "character_id": escrow.origem_id,
                "slot": slot,
                "reason": reason,
                "trace_id": trace_id,
            }),
        ),
        None => (
            ACAO_CANCELAMENTO,
            json!({
                "character_id": escrow.origem_id,
                "slot": slot,
                "trace_id": trace_id,
            }),
        ),
    };
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(ator_conta_id)
    .bind(action)
    .bind(format!("escrow:{escrow_id}"))
    .bind(detalhe.to_string())
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    Ok(MovimentoDb {
        escrow_id,
        state: "devolvido".to_string(),
        slot,
        audit_id,
    })
}
