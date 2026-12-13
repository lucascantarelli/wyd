//! Peças comuns das operações de mercado: transação, idempotência, slot e escrow.

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

use super::{ErroMercadoDb, MovimentoDb, ResultadoMercadoDb};

const SLOT_MOCHILA_MIN: i64 = 16;
const SLOT_MAX: i64 = 79;

/// Retrato de uma instância de item.
pub(super) type RetratoItem = (i32, i32, i16, bool, i16, i16, i32);

/// Linha do escrow: personagem de origem, retrato do item e estado.
pub(super) type LinhaEscrow = (i64, i32, i32, i16, bool, i16, i16, i32, String);

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

pub(super) fn map_sql(e: &sqlx::Error) -> ErroMercadoDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroMercadoDb::BancoIndisponivel,
        Some("23503") => ErroMercadoDb::PersonagemNaoEncontrado,
        Some("23514") => ErroMercadoDb::RegraViolacao,
        Some("55P03") => ErroMercadoDb::IdempotenciaEmExecucao,
        _ => ErroMercadoDb::ErroInterno,
    }
}

pub(super) fn hash_canonico(corpo: &str) -> String {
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

pub(super) fn erro_dominio(erro: &ErroMercadoDb) -> bool {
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

pub(super) async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, ErroMercadoDb> {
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

/// Conclui (ou fecha como falha) a chave e confirma a transação.
pub(super) async fn fechar(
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
                super::CHAMADOR,
                super::METODO,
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
            let _ = idem::falhar_idempotencia(&mut tx, super::CHAMADOR, super::METODO, rota, chave)
                .await;
            let _ = tx.commit().await;
            Err(erro)
        }
        Err(erro) => {
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

/// Rota de saída: devolução com motivo, cancelamento sem motivo.
pub(super) fn rota_saida(motivo: Option<&str>) -> &'static str {
    match motivo {
        Some(_) => super::ROTA_DEVOLUCAO,
        None => super::ROTA_CANCELAMENTO,
    }
}

pub(super) struct EscrowSaida {
    pub(super) origem_id: i64,
    pub(super) retrato: RetratoItem,
}

pub(super) async fn bloquear_escrow(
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

pub(super) async fn inserir_no_primeiro_slot_livre(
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
