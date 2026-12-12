//! Custódia de item do mercado (`ADM-10`, C4 §4.9–§4.12).
//!
//! Cada operação move a instância entre `game.character_item` e
//! `game.market_escrow` e grava `ops.audit_log` na mesma transação. O ator é a
//! conta do jogador (`actor_kind = 'account'`). A chave de idempotência é
//! reservada e fechada nessa transação; replay não move o item de novo.
#![allow(missing_docs)]

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

const CHAMADOR: &str = "portal";
const METODO: &str = "POST";
const ACAO_CUSTODIA: &str = "admin.escrow.hold";
const ACAO_ENTREGA: &str = "admin.escrow.deliver";
const ACAO_DEVOLUCAO: &str = "admin.escrow.return";
const ACAO_CANCELAMENTO: &str = "admin.escrow.cancel";
const ROTA_CUSTODIA: &str = "/characters/{id}/escrow";
const ROTA_ENTREGA: &str = "/escrows/{id}/deliver";
const ROTA_DEVOLUCAO: &str = "/escrows/{id}/return";
const ROTA_CANCELAMENTO: &str = "/escrows/{id}/cancel";
const SLOT_MOCHILA_MIN: i64 = 16;
const SLOT_MAX: i64 = 79;

/// Resultado de uma operação de mercado.
pub enum ResultadoMercadoDb<T> {
    Executada(T),
    Replay { status: u16, corpo: String },
}

/// Custódia criada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodiaDb {
    pub escrow_id: i64,
    pub state: String,
    pub character_id: i64,
    pub item_index: i64,
    pub qty: i64,
    pub refine: i64,
    pub ancient: bool,
    pub gem_effect: i64,
    pub gem_value: i64,
    pub audit_id: i64,
}

/// Entrega, devolução ou cancelamento concluído.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovimentoDb {
    pub escrow_id: i64,
    pub state: String,
    pub slot: i64,
    pub audit_id: i64,
}

/// Falha de uma operação de mercado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroMercadoDb {
    BancoIndisponivel,
    PersonagemNaoEncontrado,
    CustodiaNaoEncontrada,
    SlotVazio,
    ContaDivergente,
    EstadoDivergente,
    ItemJaCustodiado,
    EstadoCustodia,
    InventarioCheio,
    RegraViolacao,
    IdempotenciaReusada,
    IdempotenciaEmExecucao,
    ErroInterno,
}

/// Retrato de uma instância de item.
type RetratoItem = (i32, i32, i16, bool, i16, i16, i32);

/// Linha do escrow: personagem de origem, retrato do item e estado.
type LinhaEscrow = (i64, i32, i32, i16, bool, i16, i16, i32, String);

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

fn map_sql(e: &sqlx::Error) -> ErroMercadoDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroMercadoDb::BancoIndisponivel,
        Some("23503") => ErroMercadoDb::PersonagemNaoEncontrado,
        Some("23514") => ErroMercadoDb::RegraViolacao,
        Some("55P03") => ErroMercadoDb::IdempotenciaEmExecucao,
        _ => ErroMercadoDb::ErroInterno,
    }
}

fn hash_canonico(corpo: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(corpo.trim().as_bytes());
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn erro_dominio(erro: &ErroMercadoDb) -> bool {
    matches!(
        erro,
        ErroMercadoDb::PersonagemNaoEncontrado
            | ErroMercadoDb::CustodiaNaoEncontrada
            | ErroMercadoDb::SlotVazio
            | ErroMercadoDb::ContaDivergente
            | ErroMercadoDb::EstadoDivergente
            | ErroMercadoDb::ItemJaCustodiado
            | ErroMercadoDb::EstadoCustodia
            | ErroMercadoDb::InventarioCheio
            | ErroMercadoDb::RegraViolacao
    )
}

async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, ErroMercadoDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroMercadoDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroMercadoDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroMercadoDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroMercadoDb::ErroInterno)?;
    Ok(tx)
}

/// Custódia (`hold`) de um item da mochila.
#[allow(clippy::too_many_arguments)]
pub async fn custodiar(
    pool: &PgPool,
    character_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    slot: i16,
    expected_item_index: i64,
    listing_ref: i64,
) -> Result<ResultadoMercadoDb<CustodiaDb>, ErroMercadoDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_CUSTODIA, chave, &body_sha)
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

    let resultado = persistir_custodia(
        &mut tx,
        character_id,
        ator_conta_id,
        trace_id,
        chave,
        slot,
        expected_item_index,
        listing_ref,
    )
    .await;

    match resultado {
        Ok(resposta) => {
            let corpo = json!({
                "escrow_id": resposta.escrow_id,
                "state": resposta.state,
                "character_id": resposta.character_id,
                "item_index": resposta.item_index,
                "qty": resposta.qty,
                "refine": resposta.refine,
                "ancient": resposta.ancient,
                "gem_effect": resposta.gem_effect,
                "gem_value": resposta.gem_value,
                "audit_id": resposta.audit_id,
            })
            .to_string();
            if let Err(e) = idem::concluir_idempotencia(
                &mut tx,
                CHAMADOR,
                METODO,
                ROTA_CUSTODIA,
                chave,
                200,
                &corpo,
                Some(resposta.audit_id),
            )
            .await
            {
                let _ = tx.rollback().await;
                return Err(match e {
                    idem::ErroIdempotenciaSql::BancoIndisponivel => {
                        ErroMercadoDb::BancoIndisponivel
                    }
                    _ => ErroMercadoDb::ErroInterno,
                });
            }
            tx.commit().await.map_err(|_| ErroMercadoDb::ErroInterno)?;
            Ok(ResultadoMercadoDb::Executada(resposta))
        }
        Err(erro) if erro_dominio(&erro) => {
            let _ =
                idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_CUSTODIA, chave).await;
            let _ = tx.commit().await;
            Err(erro)
        }
        Err(erro) => {
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}
#[allow(clippy::too_many_arguments)]
async fn persistir_custodia(
    tx: &mut Transaction<'_, Postgres>,
    character_id: i64,
    ator_conta_id: i64,
    trace_id: &str,
    chave: &str,
    slot: i16,
    expected_item_index: i64,
    listing_ref: i64,
) -> Result<CustodiaDb, ErroMercadoDb> {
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

    let item: Option<RetratoItem> = sqlx::query_as(
        "SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 AND slot = $2",
    )
    .bind(character_id)
    .bind(slot)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    let item = item.ok_or(ErroMercadoDb::SlotVazio)?;
    if i64::from(item.0) != expected_item_index {
        return Err(ErroMercadoDb::EstadoDivergente);
    }

    let ja_retido: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM game.market_escrow
          WHERE listing_ref = $1 AND state = 'retido'
          LIMIT 1",
    )
    .bind(listing_ref as i32)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    if ja_retido.is_some() {
        return Err(ErroMercadoDb::ItemJaCustodiado);
    }

    let retirado: Option<RetratoItem> = sqlx::query_as(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2 AND item_index = $3
          RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(character_id)
    .bind(slot)
    .bind(item.0)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    let retirado = retirado.ok_or(ErroMercadoDb::SlotVazio)?;

    let (escrow_id, state): (i64, String) = sqlx::query_as(
        r#"
        INSERT INTO game.market_escrow
               (character_id, item_index, qty, refine, ancient, gem_effect,
                gem_value, flags, state, listing_ref, idempotency_key)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'retido', $9, $10)
        RETURNING id, state
        "#,
    )
    .bind(character_id)
    .bind(retirado.0)
    .bind(retirado.1)
    .bind(retirado.2)
    .bind(retirado.3)
    .bind(retirado.4)
    .bind(retirado.5)
    .bind(retirado.6)
    .bind(listing_ref as i32)
    .bind(chave)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    let detalhe = json!({
        "item_index": retirado.0,
        "qty": retirado.1,
        "listing_ref": listing_ref,
        "escrow_id": escrow_id,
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
    .bind(ACAO_CUSTODIA)
    .bind(format!("character:{character_id}:slot:{slot}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    Ok(CustodiaDb {
        escrow_id,
        state,
        character_id,
        item_index: i64::from(retirado.0),
        qty: i64::from(retirado.1),
        refine: i64::from(retirado.2),
        ancient: retirado.3,
        gem_effect: i64::from(retirado.4),
        gem_value: i64::from(retirado.5),
        audit_id,
    })
}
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

/// Rota de saída: devolução com motivo, cancelamento sem motivo.
fn rota_saida(motivo: Option<&str>) -> &'static str {
    match motivo {
        Some(_) => ROTA_DEVOLUCAO,
        None => ROTA_CANCELAMENTO,
    }
}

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

/// Conclui (ou fecha como falha) a chave e confirma a transação.
async fn fechar(
    mut tx: Transaction<'_, Postgres>,
    resultado: Result<MovimentoDb, ErroMercadoDb>,
    rota: &'static str,
    chave: &str,
) -> Result<ResultadoMercadoDb<MovimentoDb>, ErroMercadoDb> {
    match resultado {
        Ok(resposta) => {
            let corpo = json!({
                "escrow_id": resposta.escrow_id,
                "state": resposta.state,
                "slot": resposta.slot,
                "audit_id": resposta.audit_id,
            })
            .to_string();
            if let Err(e) = idem::concluir_idempotencia(
                &mut tx,
                CHAMADOR,
                METODO,
                rota,
                chave,
                200,
                &corpo,
                Some(resposta.audit_id),
            )
            .await
            {
                let _ = tx.rollback().await;
                return Err(match e {
                    idem::ErroIdempotenciaSql::BancoIndisponivel => {
                        ErroMercadoDb::BancoIndisponivel
                    }
                    _ => ErroMercadoDb::ErroInterno,
                });
            }
            tx.commit().await.map_err(|_| ErroMercadoDb::ErroInterno)?;
            Ok(ResultadoMercadoDb::Executada(resposta))
        }
        Err(erro) if erro_dominio(&erro) => {
            let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, rota, chave).await;
            let _ = tx.commit().await;
            Err(erro)
        }
        Err(erro) => {
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

struct EscrowSaida {
    origem_id: i64,
    retrato: RetratoItem,
}

async fn bloquear_escrow(
    tx: &mut Transaction<'_, Postgres>,
    escrow_id: i64,
    expected_state: &str,
) -> Result<EscrowSaida, ErroMercadoDb> {
    let escrow: Option<LinhaEscrow> = sqlx::query_as(
        "SELECT character_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags, state
           FROM game.market_escrow
          WHERE id = $1
          FOR UPDATE",
    )
    .bind(escrow_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;
    let (origem_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags, state) =
        escrow.ok_or(ErroMercadoDb::CustodiaNaoEncontrada)?;

    if state != expected_state {
        return Err(ErroMercadoDb::EstadoDivergente);
    }
    if state != "retido" {
        return Err(ErroMercadoDb::EstadoCustodia);
    }
    Ok(EscrowSaida {
        origem_id,
        retrato: (
            item_index, qty, refine, ancient, gem_effect, gem_value, flags,
        ),
    })
}

async fn inserir_no_primeiro_slot_livre(
    tx: &mut Transaction<'_, Postgres>,
    character_id: i64,
    retrato: RetratoItem,
) -> Result<i64, ErroMercadoDb> {
    let (item_index, qty, refine, ancient, gem_effect, gem_value, flags) = retrato;
    for _ in 0..=SLOT_MAX - SLOT_MOCHILA_MIN {
        let ocupados: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot BETWEEN $2 AND $3
              ORDER BY slot",
        )
        .bind(character_id)
        .bind(SLOT_MOCHILA_MIN as i16)
        .bind(SLOT_MAX as i16)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| map_sql(&e))?;
        let livre = (SLOT_MOCHILA_MIN..=SLOT_MAX).find(|slot| !ocupados.contains(&(*slot as i16)));
        let Some(slot) = livre else {
            return Err(ErroMercadoDb::InventarioCheio);
        };

        let inserido: Option<i16> = sqlx::query_scalar(
            r#"
            INSERT INTO game.character_item
                   (character_id, slot, item_index, qty, flags, refine, ancient,
                    gem_effect, gem_value)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (character_id, slot) DO NOTHING
            RETURNING slot
            "#,
        )
        .bind(character_id)
        .bind(slot as i16)
        .bind(item_index)
        .bind(qty)
        .bind(flags)
        .bind(refine)
        .bind(ancient)
        .bind(gem_effect)
        .bind(gem_value)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| map_sql(&e))?;
        if let Some(slot) = inserido {
            return Ok(i64::from(slot));
        }
    }
    Err(ErroMercadoDb::InventarioCheio)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_operacao_usa_metodo_e_rota_do_contrato() {
        assert_eq!(CHAMADOR, "portal");
        assert_eq!(METODO, "POST");
        assert_eq!(ROTA_CUSTODIA, "/characters/{id}/escrow");
        assert_eq!(ROTA_ENTREGA, "/escrows/{id}/deliver");
        assert_eq!(ROTA_DEVOLUCAO, "/escrows/{id}/return");
        assert_eq!(ROTA_CANCELAMENTO, "/escrows/{id}/cancel");
        assert_eq!(rota_saida(Some("disputa")), ROTA_DEVOLUCAO);
        assert_eq!(rota_saida(None), ROTA_CANCELAMENTO);
    }
}
