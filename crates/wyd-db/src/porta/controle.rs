//! Kick e broadcast (`ADM-08`, C4 §4.4/§4.5).
//!
//! A chave de idempotência é reservada antes da chamada ao `wyd-server`; a
//! transação permanece aberta durante o ack e só publica escrita local depois
//! dele. Sem ack, o `ROLLBACK` não deixa chave, auditoria nem `released_at`.
//!
//! O kick trava a linha de `game.session`, confere que ela está viva, pede o
//! encerramento ao processo do canal e atualiza `released_at`/
//! `released_reason = 'admin'` na mesma transação da auditoria. O broadcast não
//! escreve tabela de jogo: grava só a trilha em `ops.audit_log`.
//!
//! A chamada ao `wyd-server` entra pela porta [`ControleRemoto`]; o transporte
//! fica com o processo que monta a composição.
#![allow(missing_docs)]

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, Transaction};
use std::future::Future;
use std::pin::Pin;

const CHAMADOR: &str = "portal";
const METODO: &str = "POST";
const ACAO_KICK: &str = "admin.session.kick";
const ACAO_BROADCAST: &str = "admin.broadcast";
const ROTA_KICK: &str = "/sessions/{id}/kick";
const ROTA_BROADCAST: &str = "/broadcasts";

/// Resultado de kick ou broadcast.
pub enum ResultadoControleDb<T> {
    Executada(T),
    Replay { status: u16, corpo: String },
}

/// Escopo de `POST /broadcasts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscopoBroadcastDb {
    Canal { group_id: i16, channel: i16 },
    Todos,
}

impl EscopoBroadcastDb {
    /// Alvo estável de `ops.audit_log`.
    pub fn alvo(self) -> String {
        match self {
            EscopoBroadcastDb::Canal { group_id, channel } => {
                format!("channel:{group_id}:{channel}")
            }
            EscopoBroadcastDb::Todos => "all".to_string(),
        }
    }

    /// Forma do escopo no corpo enviado ao `wyd-server`.
    pub fn para_json(self) -> Value {
        match self {
            EscopoBroadcastDb::Canal { group_id, channel } => {
                json!({ "group_id": group_id, "channel": channel })
            }
            EscopoBroadcastDb::Todos => json!({ "all": true }),
        }
    }
}

/// Falha do processo de canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroControleRemoto {
    Indisponivel,
    Timeout,
}

/// Ack do kick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KickDb {
    pub session_id: i64,
    pub released_at: String,
    pub audit_id: i64,
}

/// Ack do broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BroadcastDb {
    pub delivered_to: u32,
    pub audit_id: i64,
}

/// Falha de kick/broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroControleDb {
    SessaoNaoEncontrada,
    SessaoNaoViva,
    BancoIndisponivel,
    ServidorIndisponivel,
    ServidorTimeout,
    IdempotenciaReusada,
    IdempotenciaEmExecucao,
    ErroInterno,
}

/// Porta de controle remoto do `wyd-server`.
pub trait ControleRemoto: Send + Sync {
    /// Pede o encerramento de uma sessão ao processo do canal.
    fn kick<'a>(
        &'a self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Pin<Box<dyn Future<Output = Result<(), ErroControleRemoto>> + Send + 'a>>;

    /// Envia a mensagem ao escopo pedido e devolve quantos jogadores receberam.
    fn broadcast<'a>(
        &'a self,
        escopo: EscopoBroadcastDb,
        mensagem: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<u32, ErroControleRemoto>> + Send + 'a>>;
}

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}

fn map_sql(e: &sqlx::Error) -> ErroControleDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroControleDb::BancoIndisponivel,
        Some("55P03") => ErroControleDb::IdempotenciaEmExecucao,
        _ => ErroControleDb::ErroInterno,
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

async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, ErroControleDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroControleDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(tx)
}

fn reserva(erro: idem::ErroIdempotenciaSql) -> ErroControleDb {
    match erro {
        idem::ErroIdempotenciaSql::Reusada => ErroControleDb::IdempotenciaReusada,
        idem::ErroIdempotenciaSql::EmExecucao => ErroControleDb::IdempotenciaEmExecucao,
        idem::ErroIdempotenciaSql::BancoIndisponivel => ErroControleDb::BancoIndisponivel,
        idem::ErroIdempotenciaSql::Interno => ErroControleDb::ErroInterno,
    }
}

/// Encerra uma sessão viva com idempotência, ack do canal e auditoria.
pub async fn expulsar_sessao(
    pool: &PgPool,
    controle: &dyn ControleRemoto,
    session_id: i64,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
) -> Result<ResultadoControleDb<KickDb>, ErroControleDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_KICK, chave, &body_sha).await {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoControleDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(reserva(erro));
        }
    }

    let (group_id, channel) = match carregar_sessao_viva(&mut tx, session_id).await? {
        Some(par) => par,
        None => {
            let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_KICK, chave).await;
            let _ = tx.commit().await;
            return Err(ErroControleDb::SessaoNaoEncontrada);
        }
    };
    if let Err(erro) = controle.kick(group_id, channel, session_id).await {
        let _ = tx.rollback().await;
        return Err(match erro {
            ErroControleRemoto::Indisponivel => ErroControleDb::ServidorIndisponivel,
            ErroControleRemoto::Timeout => ErroControleDb::ServidorTimeout,
        });
    }
    let Some(released_at) = liberar_sessao(&mut tx, session_id).await? else {
        let _ = tx.rollback().await;
        return Err(ErroControleDb::SessaoNaoViva);
    };
    let audit_id = auditar_kick(
        &mut tx,
        session_id,
        staff_person_id,
        trace_id,
        group_id,
        channel,
        &released_at,
    )
    .await?;

    let resposta = KickDb {
        session_id,
        released_at,
        audit_id,
    };
    let corpo = json!({
        "session_id": resposta.session_id,
        "released_at": resposta.released_at,
        "audit_id": resposta.audit_id,
    })
    .to_string();
    if let Err(erro) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        METODO,
        ROTA_KICK,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(reserva(erro));
    }
    tx.commit().await.map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(ResultadoControleDb::Executada(resposta))
}

/// Lê a sessão `FOR UPDATE`; `None` quando ela não existe ou já foi liberada.
async fn carregar_sessao_viva(
    tx: &mut Transaction<'_, Postgres>,
    session_id: i64,
) -> Result<Option<(i16, i16)>, ErroControleDb> {
    let sessao = sqlx::query_as::<_, (i16, i16, Option<String>)>(
        r#"
            SELECT group_id,
                   channel,
                   to_char(released_at AT TIME ZONE 'UTC',
                           'YYYY-MM-DD"T"HH24:MI:SS"Z"')
              FROM game.session
             WHERE id = $1
             FOR UPDATE
            "#,
    )
    .bind(session_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))?;

    match sessao {
        None | Some((_, _, Some(_))) => Ok(None),
        Some((group_id, channel, None)) => Ok(Some((group_id, channel))),
    }
}

/// Marca a sessão como liberada pelo admin; `None` quando outra transação liberou antes.
async fn liberar_sessao(
    tx: &mut Transaction<'_, Postgres>,
    session_id: i64,
) -> Result<Option<String>, ErroControleDb> {
    sqlx::query_scalar::<_, String>(
        r#"
            UPDATE game.session
               SET released_at = now(),
                   released_reason = 'admin'
             WHERE id = $1
               AND released_at IS NULL
             RETURNING to_char(released_at AT TIME ZONE 'UTC',
                               'YYYY-MM-DD"T"HH24:MI:SS"Z"')
            "#,
    )
    .bind(session_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))
}

#[allow(clippy::too_many_arguments)]
async fn auditar_kick(
    tx: &mut Transaction<'_, Postgres>,
    session_id: i64,
    staff_person_id: i64,
    trace_id: &str,
    group_id: i16,
    channel: i16,
    released_at: &str,
) -> Result<i64, ErroControleDb> {
    let detalhe = json!({
        "group_id": group_id,
        "channel": channel,
        "released_at": released_at,
        "trace_id": trace_id,
    })
    .to_string();
    sqlx::query_scalar::<_, i64>(
        r#"
            INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
            VALUES ('person', $1, $2, $3, $4)
            RETURNING id
            "#,
    )
    .bind(staff_person_id)
    .bind(ACAO_KICK)
    .bind(format!("session:{session_id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| map_sql(&e))
}

/// Envia um broadcast com idempotência, ack do canal e auditoria.
pub async fn publicar_broadcast(
    pool: &PgPool,
    controle: &dyn ControleRemoto,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    escopo: EscopoBroadcastDb,
    mensagem: &str,
) -> Result<ResultadoControleDb<BroadcastDb>, ErroControleDb> {
    let mut tx = abrir(pool).await?;
    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_BROADCAST, chave, &body_sha)
        .await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoControleDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(reserva(erro));
        }
    }

    let delivered_to = match controle.broadcast(escopo, mensagem).await {
        Ok(entregues) => entregues,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(match erro {
                ErroControleRemoto::Indisponivel => ErroControleDb::ServidorIndisponivel,
                ErroControleRemoto::Timeout => ErroControleDb::ServidorTimeout,
            });
        }
    };

    let detalhe = json!({
        "scope": escopo.para_json(),
        "delivered_to": delivered_to,
        "message_length": mensagem.chars().count(),
        "trace_id": trace_id,
    })
    .to_string();
    let audit_id = sqlx::query_scalar::<_, i64>(
        r#"
            INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
            VALUES ('person', $1, $2, $3, $4)
            RETURNING id
            "#,
    )
    .bind(staff_person_id)
    .bind(ACAO_BROADCAST)
    .bind(escopo.alvo())
    .bind(detalhe)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| map_sql(&e))?;

    let resposta = BroadcastDb {
        delivered_to,
        audit_id,
    };
    let corpo = json!({
        "delivered_to": resposta.delivered_to,
        "audit_id": resposta.audit_id,
    })
    .to_string();
    if let Err(erro) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        METODO,
        ROTA_BROADCAST,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(reserva(erro));
    }
    tx.commit().await.map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(ResultadoControleDb::Executada(resposta))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escopo_usa_alvo_e_corpo_do_wyd_server() {
        assert_eq!(CHAMADOR, "portal");
        assert_eq!(METODO, "POST");
        assert_eq!(ROTA_KICK, "/sessions/{id}/kick");
        assert_eq!(ROTA_BROADCAST, "/broadcasts");
        assert_eq!(EscopoBroadcastDb::Todos.alvo(), "all");
        assert_eq!(
            EscopoBroadcastDb::Canal {
                group_id: 1,
                channel: 2
            }
            .alvo(),
            "channel:1:2"
        );
        assert_eq!(EscopoBroadcastDb::Todos.para_json(), json!({ "all": true }));
        assert_eq!(
            EscopoBroadcastDb::Canal {
                group_id: 1,
                channel: 2
            }
            .para_json(),
            json!({ "group_id": 1, "channel": 2 })
        );
    }
}
