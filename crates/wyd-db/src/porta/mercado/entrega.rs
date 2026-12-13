//! Entrega da custódia ao comprador.

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

use super::comum::{
    abrir, bloquear_escrow, fechar, hash_canonico, inserir_no_primeiro_slot_livre, map_sql,
};
use super::{
    ErroMercadoDb, MovimentoDb, ResultadoMercadoDb, ACAO_ENTREGA, CHAMADOR, METODO, ROTA_ENTREGA,
};

#[allow(clippy::too_many_arguments)]
/// Entrega ao comprador.
pub async fn entregar(
    pool: &PgPool,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    expected_state: &str,
    character_id: i64,
) -> Result<ResultadoMercadoDb<MovimentoDb>, ErroMercadoDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_ENTREGA, chave, &body_sha)
        .await
    {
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

    let resultado = persistir_entrega(
        &mut tx,
        escrow_id,
        ator_conta_id,
        trace_id,
        expected_state,
        character_id,
    )
    .await;
    fechar(tx, resultado, ROTA_ENTREGA, chave).await
}

async fn persistir_entrega(
    tx: &mut Transaction<'_, Postgres>,
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    expected_state: &str,
    character_id: i64,
) -> Result<MovimentoDb, ErroMercadoDb> {
    let escrow = bloquear_escrow(tx, escrow_id, expected_state).await?;

    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(character_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| map_sql(&e))?;
    let conta = conta.ok_or(ErroMercadoDb::PersonagemNaoEncontrado)?;
    if conta != ator_conta_id {
        return Err(ErroMercadoDb::ContaDivergente);
    }

    let slot = inserir_no_primeiro_slot_livre(tx, character_id, escrow.retrato).await?;
    let atualizadas = sqlx::query(
        "UPDATE game.market_escrow
            SET state = 'entregue', closed_at = now()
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

    let detalhe = json!({
        "character_id": character_id,
        "slot": slot,
        "trace_id": trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(ator_conta_id)
    .bind(ACAO_ENTREGA)
    .bind(format!("escrow:{escrow_id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    Ok(MovimentoDb {
        escrow_id,
        state: "entregue".to_string(),
        slot,
        audit_id,
    })
}
