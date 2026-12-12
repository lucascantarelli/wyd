#![allow(missing_docs)]
//! Canal (`PUT /channels/{group_id}/{channel}`).

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::PgPool;

pub enum ResultadoCanalDb {
    Executada(CanalAlterado),
    Replay { status: u16, corpo: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalAlterado {
    pub group_id: i16,
    pub channel: i16,
    pub host: String,
    pub status_url: String,
    pub enabled: bool,
    pub max_players: i32,
    pub maintenance: bool,
    pub role: String,
    pub note: String,
    pub updated_at: String,
    pub audit_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroCanalDb {
    BancoIndisponivel,
    CanalNaoEncontrado,
    RegraViolacao,
    IdempotenciaReusada,
    IdempotenciaEmExecucao,
    ErroInterno,
}

const CHAMADOR: &str = "portal";
const ROTA_CANAL: &str = "/channels/{group_id}/{channel}";
const ACAO_CANAL: &str = "admin.channel.update";

fn codigo_sql(e: &sqlx::Error) -> Option<String> {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
}
fn map_sql(e: &sqlx::Error) -> ErroCanalDb {
    match codigo_sql(e).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroCanalDb::BancoIndisponivel,
        Some("23503") => ErroCanalDb::CanalNaoEncontrado,
        Some("23514") => ErroCanalDb::RegraViolacao,
        Some("55P03") => ErroCanalDb::IdempotenciaEmExecucao,
        _ => ErroCanalDb::ErroInterno,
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

#[allow(clippy::too_many_arguments)]
pub async fn alterar_canal(
    pool: &PgPool,
    group_id: i16,
    channel: i16,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    max_players: i32,
    maintenance: bool,
    role: &str,
    enabled: bool,
    note: Option<String>,
) -> Result<ResultadoCanalDb, ErroCanalDb> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ErroCanalDb::BancoIndisponivel)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCanalDb::ErroInterno)?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCanalDb::ErroInterno)?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ErroCanalDb::ErroInterno)?;

    let body_sha = hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(&mut tx, CHAMADOR, "PUT", ROTA_CANAL, chave, &body_sha).await {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoCanalDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(idem::ErroIdempotenciaSql::Reusada) => {
            let _ = tx.rollback().await;
            return Err(ErroCanalDb::IdempotenciaReusada);
        }
        Err(idem::ErroIdempotenciaSql::EmExecucao) => {
            let _ = tx.rollback().await;
            return Err(ErroCanalDb::IdempotenciaEmExecucao);
        }
        Err(idem::ErroIdempotenciaSql::BancoIndisponivel) => {
            let _ = tx.rollback().await;
            return Err(ErroCanalDb::BancoIndisponivel);
        }
        Err(idem::ErroIdempotenciaSql::Interno) => {
            let _ = tx.rollback().await;
            return Err(ErroCanalDb::ErroInterno);
        }
    }

    // persistir
    // ler antes
    let antes = sqlx::query_as::<_, (bool, Option<i32>, Option<bool>, Option<String>)>(
        "SELECT enabled, max_players, maintenance, role FROM game.server_channel WHERE group_id = $1 AND channel = $2 FOR UPDATE"
    ).bind(group_id).bind(channel).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?.ok_or(ErroCanalDb::CanalNaoEncontrado)?;
    let (enabled_antes, maxp_antes, maint_antes, role_antes) = antes;
    let maxp_antes = maxp_antes.ok_or(ErroCanalDb::RegraViolacao)?;
    let maint_antes = maint_antes.ok_or(ErroCanalDb::RegraViolacao)?;
    let role_antes = role_antes.ok_or(ErroCanalDb::RegraViolacao)?;

    // atualizar
    let depois = sqlx::query_as::<_, (String, String, bool, Option<i32>, Option<bool>, Option<String>, String, String)>(
        "UPDATE game.server_channel SET max_players = $3, maintenance = $4, role = $5, enabled = $6 WHERE group_id = $1 AND channel = $2 RETURNING host, status_url, enabled, max_players, maintenance, role, note, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
    ).bind(group_id).bind(channel).bind(max_players).bind(maintenance).bind(role).bind(enabled).fetch_optional(&mut *tx).await.map_err(|e| map_sql(&e))?.ok_or(ErroCanalDb::CanalNaoEncontrado)?;
    let (host, status_url, enabled2, maxp2, maint2, role2, note_gravada, updated_at) = depois;
    let maxp2 = maxp2.ok_or(ErroCanalDb::RegraViolacao)?;
    let maint2 = maint2.ok_or(ErroCanalDb::RegraViolacao)?;
    let role2 = role2.ok_or(ErroCanalDb::RegraViolacao)?;

    // auditar
    let detalhe = json!({"before":{"max_players":maxp_antes,"maintenance":maint_antes,"role":role_antes,"enabled":enabled_antes},"after":{"max_players":maxp2,"maintenance":maint2,"role":role2,"enabled":enabled2},"trace_id":trace_id,"note":note}).to_string();
    let audit_id: i64 = sqlx::query_scalar("INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, $2, $3, $4) RETURNING id")
        .bind(staff_person_id).bind(ACAO_CANAL).bind(format!("channel:{group_id}:{channel}")).bind(detalhe).fetch_one(&mut *tx).await.map_err(|e| map_sql(&e))?;

    let resposta_corpo = json!({"group_id":group_id,"channel":channel,"host":host,"status_url":status_url,"enabled":enabled2,"max_players":maxp2,"maintenance":maint2,"role":role2,"note":note_gravada,"updated_at":updated_at,"audit_id":audit_id}).to_string();
    if let Err(e) = idem::concluir_idempotencia(
        &mut tx,
        CHAMADOR,
        "PUT",
        ROTA_CANAL,
        chave,
        200,
        &resposta_corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(match e {
            idem::ErroIdempotenciaSql::BancoIndisponivel => ErroCanalDb::BancoIndisponivel,
            _ => ErroCanalDb::ErroInterno,
        });
    }
    tx.commit().await.map_err(|_| ErroCanalDb::ErroInterno)?;
    Ok(ResultadoCanalDb::Executada(CanalAlterado {
        group_id,
        channel,
        host,
        status_url,
        enabled: enabled2,
        max_players: maxp2,
        maintenance: maint2,
        role: role2,
        note: note_gravada,
        updated_at,
        audit_id,
    }))
}
