//! Ajuste de carteira (`POST /accounts/{id}/wallet-adjustments`).

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::PgPool;

/// Resultado de um ajuste de carteira.
pub enum ResultadoCarteiraDb {
    /// O ajuste foi gravado nesta chamada.
    Executada(CarteiraAjustada),
    /// A chave de idempotência já tinha resposta: devolve o corpo gravado.
    Replay {
        /// Código HTTP da resposta original.
        status: u16,
        /// Corpo JSON da resposta original.
        corpo: String,
    },
}

/// Estado da carteira depois do ajuste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarteiraAjustada {
    /// Conta dona da carteira.
    pub account_id: i64,
    /// Saldo em moeda do jogo depois do ajuste.
    pub coin: i64,
    /// Identificador da linha do livro-caixa criada.
    pub ledger_id: i64,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Falha de um ajuste de carteira.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroCarteiraDb {
    /// O banco recusou a conexão ou a permissão.
    BancoIndisponivel,
    /// A conta não tem carteira registrada.
    CarteiraNaoEncontrada,
    /// O saldo lido diverge do valor esperado pelo cliente.
    EstadoDivergente,
    /// O saldo resultante sairia da faixa permitida.
    RegraViolacao,
    /// A chave já foi usada com outro corpo.
    IdempotenciaReusada,
    /// Outra chamada está em execução com a mesma chave.
    IdempotenciaEmExecucao,
    /// Falha inesperada de banco ou de serialização.
    ErroInterno,
}

const CHAMADOR: &str = "portal";
const ROTA_CARTEIRA: &str = "/accounts/{id}/wallet-adjustments";
const ACAO_CARTEIRA: &str = "admin.wallet.adjust";
const MOEDA_MAX: i64 = 2147483647;

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

fn map_sql(e: &sqlx::Error) -> ErroCarteiraDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroCarteiraDb::BancoIndisponivel,
        Some("23503") => ErroCarteiraDb::CarteiraNaoEncontrada,
        Some("23514") => ErroCarteiraDb::RegraViolacao,
        _ => ErroCarteiraDb::ErroInterno,
    }
}

fn hash_canonico(corpo: &str) -> String {
    crate::adaptador::postgres::resumo::hash_canonico(corpo)
}

fn calcular_novo_saldo(atual: i64, delta: i64) -> Result<i64, ErroCarteiraDb> {
    let novo = atual
        .checked_add(delta)
        .ok_or(ErroCarteiraDb::RegraViolacao)?;
    if (0..=MOEDA_MAX).contains(&novo) {
        Ok(novo)
    } else {
        Err(ErroCarteiraDb::RegraViolacao)
    }
}

#[allow(clippy::too_many_arguments)]
/// Soma `delta` ao saldo da conta, grava o livro-caixa e a auditoria.
pub async fn ajustar_carteira(
    pool: &PgPool,
    conta_id: i64,
    staff_person_id: i64,
    delta: i64,
    reason: &str,
    expected_coin: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
) -> Result<ResultadoCarteiraDb, ErroCarteiraDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroCarteiraDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCarteiraDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCarteiraDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCarteiraDb::ErroInterno)?;

    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_CARTEIRA, chave, &body_sha)
        .await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoCarteiraDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroCarteiraDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroCarteiraDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroCarteiraDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroCarteiraDb::ErroInterno);
        }
    }

    // persistir
    let atual: Option<i64> =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1 FOR UPDATE")
            .bind(conta_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| map_sql(&e))?;
    let Some(atual) = atual else {
        // Carteira ausente: a reserva `in_progress` vira `failed` e commita (contrato C4).
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_CARTEIRA, chave).await;
        let _ = tx.commit().await;
        return Err(ErroCarteiraDb::CarteiraNaoEncontrada);
    };
    if atual != expected_coin {
        let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_CARTEIRA, chave).await;
        let _ = tx.commit().await;
        return Err(ErroCarteiraDb::EstadoDivergente);
    }
    let novo = match calcular_novo_saldo(atual, delta) {
        Ok(v) => v,
        Err(e) => {
            let _ =
                idem::falhar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_CARTEIRA, chave).await;
            let _ = tx.commit().await;
            return Err(e);
        }
    };

    sqlx::query("UPDATE game.account_wallet SET coin = $2 WHERE account_id = $1")
        .bind(conta_id)
        .bind(novo)
        .execute(&mut *tx)
        .await
        .map_err(|e| map_sql(&e))?;
    let ledger_id: i64 = sqlx::query_scalar("INSERT INTO game.account_ledger (account_id, delta, balance_after, reason) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(conta_id).bind(delta).bind(novo).bind(reason).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;
    let detalhe = json!({"before":{"coin":atual},"after":{"coin":novo},"delta":delta,"ledger_id":ledger_id,"trace_id":trace_id}).to_string();
    let audit_id: i64 = sqlx::query_scalar("INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, $2, $3, $4) RETURNING id")
        .bind(staff_person_id).bind(ACAO_CARTEIRA).bind(format!("account:{conta_id}")).bind(detalhe).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;

    let corpo =
        json!({"account_id":conta_id,"coin":novo,"ledger_id":ledger_id,"audit_id":audit_id})
            .to_string();
    if let Err(e) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        "POST",
        ROTA_CARTEIRA,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(match e {
            idem::ErroIdempotenciaSql::BancoIndisponivel => ErroCarteiraDb::BancoIndisponivel,
            _ => ErroCarteiraDb::ErroInterno,
        });
    }
    tx.commit().await.map_err(|_| ErroCarteiraDb::ErroInterno)?;
    Ok(ResultadoCarteiraDb::Executada(CarteiraAjustada {
        account_id: conta_id,
        coin: novo,
        ledger_id,
        audit_id,
    }))
}
