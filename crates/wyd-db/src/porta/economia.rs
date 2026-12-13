//! Economia (`PUT /cities/{code}/tax`, `PUT /items/{item_index}/prices/{npc_id}`).

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::PgPool;

mod comum;
use comum::{hash_canonico, map_sql};

/// Resultado de uma alteração de imposto municipal.
pub enum ResultadoImpostoDb {
    /// A alteração foi gravada nesta chamada.
    Executada(ImpostoAlterado),
    /// A chave de idempotência já tinha resposta: devolve o corpo gravado.
    Replay {
        /// Código HTTP da resposta original.
        status: u16,
        /// Corpo JSON da resposta original.
        corpo: String,
    },
}

/// Estado do imposto depois da alteração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpostoAlterado {
    /// Código da cidade.
    pub code: String,
    /// Alíquota em pontos-base (1/100 de 1%).
    pub tax_rate_bps: i32,
    /// Instante da gravação em RFC 3339 UTC.
    pub updated_at: String,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Resultado de uma alteração de preço de item por NPC.
pub enum ResultadoPrecoDb {
    /// O preço foi gravado nesta chamada.
    Executada(PrecoAlterado),
    /// A chave de idempotência já tinha resposta: devolve o corpo gravado.
    Replay {
        /// Código HTTP da resposta original.
        status: u16,
        /// Corpo JSON da resposta original.
        corpo: String,
    },
}

/// Estado do preço depois da alteração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecoAlterado {
    /// Índice do item no catálogo.
    pub item_index: i32,
    /// Identificador do NPC que vende o item.
    pub npc_id: i32,
    /// Preço de compra em moeda do jogo.
    pub buy_price: i64,
    /// Preço de venda em moeda do jogo.
    pub sell_price: i64,
    /// Instante da gravação em RFC 3339 UTC.
    pub updated_at: String,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Falha de uma alteração de economia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroEconomiaDb {
    /// O banco recusou a conexão ou a permissão.
    BancoIndisponivel,
    /// A cidade pedida não existe.
    CidadeNaoEncontrada,
    /// O par item/NPC não tem preço cadastrado.
    ItemNaoEncontrado,
    /// O estado lido diverge do valor esperado pelo cliente.
    EstadoDivergente,
    /// Uma restrição do banco (`CHECK`) foi violada.
    RegraViolacao,
    /// A chave já foi usada com outro corpo.
    IdempotenciaReusada,
    /// Outra chamada está em execução com a mesma chave.
    IdempotenciaEmExecucao,
    /// Falha inesperada de banco ou de serialização.
    ErroInterno,
}

const CHAMADOR: &str = "portal";
const ROTA_IMPOSTO: &str = "/cities/{code}/tax";
const ROTA_PRECO: &str = "/items/{item_index}/prices/{npc_id}";
const ACAO_IMPOSTO: &str = "admin.city.tax";
const ACAO_PRECO: &str = "admin.item.price";

#[allow(clippy::too_many_arguments)]
/// Altera a alíquota de imposto da cidade de forma idempotente e auditada.
pub async fn alterar_imposto(
    pool: &PgPool,
    code: &str,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    tax_rate_bps: i64,
    expected_tax_rate_bps: i64,
) -> Result<ResultadoImpostoDb, ErroEconomiaDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroEconomiaDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_IMPOSTO, chave, &body_sha).await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoImpostoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::ErroInterno);
        }
    }
    // persistir
    let antes: Option<i32> =
        sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = $1 FOR UPDATE")
            .bind(code)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| map_sql(&e))?;
    let antes = antes.ok_or(ErroEconomiaDb::CidadeNaoEncontrada)?;
    if antes as i64 != expected_tax_rate_bps {
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_IMPOSTO, chave).await;
        let _ = tx.commit().await;
        return Err(ErroEconomiaDb::EstadoDivergente);
    }
    let novo = tax_rate_bps as i32;
    let (code2, tax_rate_bps2, updated_at): (String, i32, String) = sqlx::query_as(
        "UPDATE game.city SET tax_rate_bps = $2 WHERE code = $1 RETURNING code, tax_rate_bps, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
    ).bind(code).bind(novo).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?.ok_or(ErroEconomiaDb::CidadeNaoEncontrada)?;
    let detalhe = json!({"before":{"tax_rate_bps":antes},"after":{"tax_rate_bps":tax_rate_bps2},"trace_id":trace_id}).to_string();
    let audit_id: i64 = sqlx::query_scalar("INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, $2, $3, $4) RETURNING id")
        .bind(staff_person_id).bind(ACAO_IMPOSTO).bind(format!("city:{code2}")).bind(detalhe).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let corpo = json!({"code":code2,"tax_rate_bps":tax_rate_bps2,"updated_at":updated_at,"audit_id":audit_id}).to_string();
    if let Err(e) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        "PUT",
        ROTA_IMPOSTO,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(match e {
            idem::ErroIdempotenciaSql::BancoIndisponivel => ErroEconomiaDb::BancoIndisponivel,
            _ => ErroEconomiaDb::ErroInterno,
        });
    }
    tx.commit().await.map_err(|_| ErroEconomiaDb::ErroInterno)?;
    Ok(ResultadoImpostoDb::Executada(ImpostoAlterado {
        code: code2,
        tax_rate_bps: tax_rate_bps2,
        updated_at,
        audit_id,
    }))
}
#[allow(clippy::too_many_arguments)]
/// Altera o preço de compra e venda de um item para um NPC, com auditoria.
pub async fn alterar_preco(
    pool: &PgPool,
    item_index: i32,
    npc_id: i32,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    buy_price: i64,
    sell_price: i64,
    expected_buy_price: i64,
    expected_sell_price: i64,
) -> Result<ResultadoPrecoDb, ErroEconomiaDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroEconomiaDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroEconomiaDb::ErroInterno)?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_PRECO, chave, &body_sha).await {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoPrecoDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroEconomiaDb::ErroInterno);
        }
    }
    // travar
    let antes: Option<(i64, i64)> = sqlx::query_as("SELECT buy_price, sell_price FROM game.item_price WHERE item_index = $1 AND npc_id = $2 FOR UPDATE")
        .bind(item_index).bind(npc_id).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let (buy_antes, sell_antes) = antes.ok_or(ErroEconomiaDb::ItemNaoEncontrado)?;
    if buy_antes != expected_buy_price || sell_antes != expected_sell_price {
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_PRECO, chave).await;
        let _ = tx.commit().await;
        return Err(ErroEconomiaDb::EstadoDivergente);
    }
    // gravar
    let (buy_price2, sell_price2, updated_at): (i64, i64, String) = sqlx::query_as(
        "UPDATE game.item_price SET buy_price = $3, sell_price = $4 WHERE item_index = $1 AND npc_id = $2 RETURNING buy_price, sell_price, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
    ).bind(item_index).bind(npc_id).bind(buy_price).bind(sell_price).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?.ok_or(ErroEconomiaDb::ItemNaoEncontrado)?;
    // auditar
    let detalhe = json!({"before":{"buy_price":buy_antes,"sell_price":sell_antes},"after":{"buy_price":buy_price2,"sell_price":sell_price2},"trace_id":trace_id}).to_string();
    let audit_id: i64 = sqlx::query_scalar("INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, $2, $3, $4) RETURNING id")
        .bind(staff_person_id).bind(ACAO_PRECO).bind(format!("item:{item_index}:{npc_id}")).bind(detalhe).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let corpo = json!({"item_index":item_index,"npc_id":npc_id,"buy_price":buy_price2,"sell_price":sell_price2,"updated_at":updated_at,"audit_id":audit_id}).to_string();
    if let Err(e) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        "PUT",
        ROTA_PRECO,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(match e {
            idem::ErroIdempotenciaSql::BancoIndisponivel => ErroEconomiaDb::BancoIndisponivel,
            _ => ErroEconomiaDb::ErroInterno,
        });
    }
    tx.commit().await.map_err(|_| ErroEconomiaDb::ErroInterno)?;
    Ok(ResultadoPrecoDb::Executada(PrecoAlterado {
        item_index,
        npc_id,
        buy_price: buy_price2,
        sell_price: sell_price2,
        updated_at,
        audit_id,
    }))
}
