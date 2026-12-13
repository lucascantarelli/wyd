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

use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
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
    /// A ação foi concluída nesta chamada.
    Executada(T),
    /// A chave de idempotência já tinha resposta: devolve o corpo gravado.
    Replay {
        /// Código HTTP da resposta original.
        status: u16,
        /// Corpo JSON da resposta original.
        corpo: String,
    },
}

mod escopo;
pub use escopo::EscopoBroadcastDb;

/// Falha do processo de canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroControleRemoto {
    /// O processo não respondeu.
    Indisponivel,
    /// O processo não respondeu dentro do prazo.
    Timeout,
}

/// Ack do kick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KickDb {
    /// Sessão encerrada.
    pub session_id: i64,
    /// Instante da liberação em RFC 3339 UTC.
    pub released_at: String,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Ack do broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BroadcastDb {
    /// Quantidade de jogadores que receberam a mensagem.
    pub delivered_to: u32,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Falha de kick/broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroControleDb {
    /// A sessão não existe ou já foi liberada.
    SessaoNaoEncontrada,
    /// A sessão foi liberada por outra transação durante o kick.
    SessaoNaoViva,
    /// O banco recusou a conexão ou a permissão.
    BancoIndisponivel,
    /// O `wyd-server` não respondeu.
    ServidorIndisponivel,
    /// O `wyd-server` não respondeu dentro do prazo.
    ServidorTimeout,
    /// A chave já foi usada com outro corpo.
    IdempotenciaReusada,
    /// Outra chamada está em execução com a mesma chave.
    IdempotenciaEmExecucao,
    /// Falha inesperada de banco ou de serialização.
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

/// Encerra a sessão viva, grava a auditoria e fecha a chave de idempotência.
pub async fn expulsar_sessao(
    pool: &PgPool,
    controle: &dyn ControleRemoto,
    session_id: i64,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
) -> Result<ResultadoControleDb<KickDb>, ErroControleDb> {
    let mut tx = helpers::abrir(pool).await?;
    let body_sha = helpers::hash_canonico(corpo_json);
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
            return Err(helpers::reserva(erro));
        }
    }

    let (group_id, channel) = match carregar_sessao(&mut tx, session_id).await? {
        EstadoSessao::Viva(par) => par,
        EstadoSessao::Ausente => {
            let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_KICK, chave).await;
            let _ = tx.commit().await;
            return Err(ErroControleDb::SessaoNaoEncontrada);
        }
        EstadoSessao::Liberada => {
            // Sessão existe e já foi liberada: `409` de "não viva", não `404`.
            let _ = idem::falhar_idempotencia(&mut tx, CHAMADOR, METODO, ROTA_KICK, chave).await;
            let _ = tx.commit().await;
            return Err(ErroControleDb::SessaoNaoViva);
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
        return Err(helpers::reserva(erro));
    }
    tx.commit().await.map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(ResultadoControleDb::Executada(resposta))
}

/// Lê a sessão `FOR UPDATE`; `None` quando ela não existe ou já foi liberada.
/// Estado da sessão alvo do kick.
///
/// `Ausente` e `Liberada` são respostas diferentes: `404` para id que não existe e `409` para
/// sessão que já foi encerrada (`released_at` preenchido).
enum EstadoSessao {
    Ausente,
    Liberada,
    Viva((i16, i16)),
}

async fn carregar_sessao(
    tx: &mut Transaction<'_, Postgres>,
    session_id: i64,
) -> Result<EstadoSessao, ErroControleDb> {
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
    .map_err(|e| helpers::map_sql(&e))?;

    match sessao {
        None => Ok(EstadoSessao::Ausente),
        Some((_, _, Some(_))) => Ok(EstadoSessao::Liberada),
        Some((group_id, channel, None)) => Ok(EstadoSessao::Viva((group_id, channel))),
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
    .map_err(|e| helpers::map_sql(&e))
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
    .map_err(|e| helpers::map_sql(&e))
}

mod broadcast;
mod helpers;
pub use broadcast::publicar_broadcast;
