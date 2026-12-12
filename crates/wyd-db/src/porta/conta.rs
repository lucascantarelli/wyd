//! Provisionamento de conta de jogo (`POST /accounts`).

use crate::adaptador::postgres::conta as sql_conta;
use crate::adaptador::postgres::idempotencia as sql_idem;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

/// Resultado de um provisionamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoContaDb {
    /// A conta e a carteira foram gravadas e auditadas.
    Executada(ContaCriada),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Estado da conta devolvido no `201`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContaCriada {
    /// Identificador de `game.account`.
    pub id: i64,
    /// Vaga ocupada (1–5).
    pub slot: i16,
    /// Saldo inicial da carteira; sempre zero na criação.
    pub coin: i64,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

/// Erro do provisionamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroContaDb {
    /// Falha de banco ou de privilégio.
    BancoIndisponivel,
    /// Quinta conta já usada.
    SemVaga,
    /// Login já usado por outra conta.
    LoginEmUso,
    /// Pessoa inexistente.
    PessoaNaoEncontrada,
    /// Regra violada.
    RegraViolacao,
    /// Mesma chave com corpo diferente.
    IdempotenciaReusada,
    /// Mesma chave ainda em execução.
    IdempotenciaEmExecucao,
    /// Falha inesperada.
    ErroInterno,
}

const CHAMADOR: &str = "portal";
const ROTA_CONTA: &str = "/accounts";
const MAX_CONTAS: i64 = 5;

/// Cria a conta e a carteira com idempotência, trava por pessoa e auditoria.
pub async fn criar_conta(
    pool: &PgPool,
    person_id: i64,
    login: &str,
    password_hash: &str,
    pin_hash: &str,
    chave: &str,
    corpo_json: &str,
) -> Result<ResultadoContaDb, ErroContaDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroContaDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroContaDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroContaDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroContaDb::ErroInterno)?;

    let body_sha = hash_canonico(corpo_json);
    let ctx_chamador = CHAMADOR;
    let ctx_metodo = "POST";

    match sql_idem::iniciar_idempotencia(
        &mut tx,
        ctx_chamador,
        ctx_metodo,
        ROTA_CONTA,
        chave,
        &body_sha,
    )
    .await
    {
        Ok(sql_idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoContaDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(sql_idem::InicioSql::Executar) => {}
        Err(sql_idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroContaDb::IdempotenciaReusada);
        }
        Err(sql_idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroContaDb::IdempotenciaEmExecucao);
        }
        Err(sql_idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroContaDb::BancoIndisponivel);
        }
        Err(sql_idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroContaDb::ErroInterno);
        }
    }

    // persistir
    let persist_result = persistir_conta(&mut tx, person_id, login, password_hash, pin_hash).await;

    match persist_result {
        Ok((id, slot, audit_id)) => {
            let resposta_corpo = serde_json::json!({
                "id": id,
                "slot": slot,
                "status": "active",
                "coin": 0_i64,
                "audit_id": audit_id,
            })
            .to_string();
            if let Err(erro) = sql_idem::concluir_idempotencia(
                &mut tx,
                CHAMADOR,
                "POST",
                ROTA_CONTA,
                chave,
                201,
                &resposta_corpo,
                Some(audit_id),
            )
            .await
            {
                let _ = tx.rollback().await;
                return Err(map_idem(erro));
            }
            tx.commit().await.map_err(|_| ErroContaDb::ErroInterno)?;
            Ok(ResultadoContaDb::Executada(ContaCriada {
                id,
                slot,
                coin: 0,
                audit_id,
            }))
        }
        Err(erro) => {
            // erros de regra: falhar idempotência e commit
            let is_regra = matches!(
                erro,
                ErroContaDb::SemVaga
                    | ErroContaDb::PessoaNaoEncontrada
                    | ErroContaDb::LoginEmUso
                    | ErroContaDb::RegraViolacao
            );
            if is_regra {
                let _ = sql_idem::falhar_idempotencia(&mut tx, CHAMADOR, "POST", ROTA_CONTA, chave)
                    .await;
                let _ = tx.commit().await;
                return Err(erro);
            }
            let _ = tx.rollback().await;
            Err(erro)
        }
    }
}

async fn persistir_conta(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    person_id: i64,
    login: &str,
    password_hash: &str,
    pin_hash: &str,
) -> Result<(i64, i16, i64), ErroContaDb> {
    sql_conta::travar_por_pessoa(tx, person_id)
        .await
        .map_err(map_sql)?;
    let slot = sql_conta::vaga_livre(tx, person_id, MAX_CONTAS)
        .await
        .map_err(|e| {
            // RowNotFound pode ser teto ou vaga; tratar como SemVaga
            let _ = e;
            ErroContaDb::SemVaga
        })?;
    let id = sql_conta::inserir_conta(tx, person_id, slot, login, password_hash, pin_hash)
        .await
        .map_err(|e| {
            let code = e
                .as_database_error()
                .and_then(|d| d.code())
                .map(|c| c.into_owned());
            let constraint = e
                .as_database_error()
                .and_then(|d| d.constraint())
                .map(str::to_string);
            match code.as_deref() {
                Some("23505") => match constraint.as_deref() {
                    Some("ux_account_login") => ErroContaDb::LoginEmUso,
                    Some("ux_account_slot") => ErroContaDb::SemVaga,
                    _ => ErroContaDb::ErroInterno,
                },
                Some("23503") => ErroContaDb::PessoaNaoEncontrada,
                Some("23514") => ErroContaDb::RegraViolacao,
                Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
                | Some("57P01") => ErroContaDb::BancoIndisponivel,
                _ => ErroContaDb::ErroInterno,
            }
        })?;
    sql_conta::abrir_carteira(tx, id).await.map_err(map_sql)?;
    let audit_id = sql_conta::auditar_conta(tx, person_id, id, slot, login, "")
        .await
        .map_err(map_sql)?;
    Ok((id, slot, audit_id))
}

fn map_sql(e: sqlx::Error) -> ErroContaDb {
    let code = e
        .as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned());
    match code.as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroContaDb::BancoIndisponivel,
        _ => ErroContaDb::ErroInterno,
    }
}

fn map_idem(e: sql_idem::ErroIdempotenciaSql) -> ErroContaDb {
    match e {
        sql_idem::ErroIdempotenciaSql::Reusada => ErroContaDb::IdempotenciaReusada,
        sql_idem::ErroIdempotenciaSql::EmExecucao => ErroContaDb::IdempotenciaEmExecucao,
        sql_idem::ErroIdempotenciaSql::BancoIndisponivel => ErroContaDb::BancoIndisponivel,
        sql_idem::ErroIdempotenciaSql::Interno => ErroContaDb::ErroInterno,
    }
}

fn hash_canonico(corpo: &str) -> String {
    // tenta canonicalizar JSON
    if let Ok(valor) = serde_json::from_str::<Value>(corpo) {
        let canonico = canonicalizar(&valor);
        return sha256_hex(&canonico);
    }
    sha256_hex(corpo.trim())
}

fn canonicalizar(valor: &Value) -> String {
    match valor {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_default(),
        Value::Array(itens) => {
            let mut s = String::from("[");
            for (i, item) in itens.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&canonicalizar(item));
            }
            s.push(']');
            s
        }
        Value::Object(mapa) => {
            let mut chaves: Vec<&String> = mapa.keys().collect();
            chaves.sort();
            let mut s = String::from("{");
            for (i, chave) in chaves.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                let nome = serde_json::to_string(chave).unwrap_or_default();
                s.push_str(&nome);
                s.push(':');
                if let Some(item) = mapa.get(*chave) {
                    s.push_str(&canonicalizar(item));
                }
            }
            s.push('}');
            s
        }
    }
}

fn sha256_hex(dados: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(dados.as_bytes());
    let digest = hasher.finalize();
    let mut saida = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}
