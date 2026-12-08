//! Persistência do kick e do broadcast (ADM-08, C4 §4.4/§4.5).
//!
//! A chave de idempotência é reservada antes da chamada ao `wyd-server`; a
//! transação permanece aberta durante o ack e só publica escrita local depois
//! dele. Sem ack, o `ROLLBACK` não deixa chave, auditoria nem `released_at`.
//!
//! O kick trava a linha de `game.session`, confere que ela está viva, pede o
//! encerramento ao processo do canal e atualiza `released_at`/
//! `released_reason = 'admin'` na mesma transação da auditoria. O broadcast não
//! escreve tabela de jogo: grava só a trilha em `ops.audit_log`.

use super::{
    codigo_sql, concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
    ResultadoAcao, CHAMADOR, PRAZO_TRANSACAO,
};
use crate::acoes::controle::{
    CorpoBroadcast, CorpoKick, ErroControle, RespostaBroadcast, RespostaKick,
};
use crate::idempotencia::ContextoIdempotencia;
use crate::server::{CanalControle, PRAZO_CONTROLE};
use serde_json::json;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

const ACAO_KICK: &str = "admin.session.kick";
const ACAO_BROADCAST: &str = "admin.broadcast";
const ROTA_KICK: &str = "/sessions/{id}/kick";
const ROTA_BROADCAST: &str = "/broadcasts";

/// Pedido de kick já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoKick {
    /// Sessão alvo do caminho.
    pub session_id: i64,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado (a nota não vai para o banco).
    pub corpo: CorpoKick,
}

/// Pedido de broadcast já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoBroadcast {
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoBroadcast,
}

/// Resultado do kick.
pub type ResultadoKick = ResultadoAcao<RespostaKick>;
/// Resultado do broadcast.
pub type ResultadoBroadcast = ResultadoAcao<RespostaBroadcast>;

impl Banco {
    /// Executa o kick com idempotência, chamada de controle e auditoria.
    ///
    /// Sessão ausente é `404`; já liberada é `409`; processo do canal
    /// indisponível é `503`; timeout é `504`. Os três últimos não gravam
    /// `released_at` nem auditoria.
    pub async fn expulsar_sessao(
        &self,
        controle: &dyn CanalControle,
        pedido: &PedidoKick,
    ) -> Result<ResultadoKick, ErroControle> {
        pedido.corpo.validar()?;
        let prazo = PRAZO_TRANSACAO + PRAZO_CONTROLE;
        match timeout(prazo, self.expulsar_sessao_interna(controle, pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroControle::ErroInterno),
        }
    }

    async fn expulsar_sessao_interna(
        &self,
        controle: &dyn CanalControle,
        pedido: &PedidoKick,
    ) -> Result<ResultadoKick, ErroControle> {
        let mut tx = self
            .abrir_transacao_padrao(ErroControle::BancoIndisponivel, ErroControle::ErroInterno)
            .await?;
        let ctx = contexto_kick(pedido);

        if let Some(replay) = reservar_chave(&mut tx, &ctx).await? {
            let _ = tx.rollback().await;
            return Ok(replay);
        }
        let (group_id, channel) = match carregar_sessao_viva(&mut tx, pedido).await? {
            SessaoKick::Viva { group_id, channel } => (group_id, channel),
            SessaoKick::Recusada(erro) => return Err(recusar_e_fechar(tx, &ctx, erro).await?),
        };
        if let Err(erro) = controle.kick(group_id, channel, pedido.session_id).await {
            let _ = tx.rollback().await;
            return Err(erro.into());
        }
        let Some(released_at) = liberar_sessao(&mut tx, pedido).await? else {
            let _ = tx.rollback().await;
            return Err(ErroControle::SessaoNaoViva);
        };
        let audit_id = auditar_kick(&mut tx, pedido, group_id, channel, &released_at).await?;
        concluir_e_confirmar(
            tx,
            &ctx,
            RespostaKick {
                session_id: pedido.session_id,
                released_at,
                audit_id,
            },
        )
        .await
    }

    /// Executa o broadcast com idempotência, chamada de controle e auditoria.
    ///
    /// Não existe `INSERT` em tabela de jogo. O `delivered_to` do ack entra na
    /// resposta e na auditoria; a mensagem em si não é persistida.
    pub async fn publicar_broadcast(
        &self,
        controle: &dyn CanalControle,
        pedido: &PedidoBroadcast,
    ) -> Result<ResultadoBroadcast, ErroControle> {
        pedido.corpo.validar()?;
        let prazo = PRAZO_TRANSACAO + PRAZO_CONTROLE;
        match timeout(prazo, self.publicar_broadcast_interno(controle, pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroControle::ErroInterno),
        }
    }

    async fn publicar_broadcast_interno(
        &self,
        controle: &dyn CanalControle,
        pedido: &PedidoBroadcast,
    ) -> Result<ResultadoBroadcast, ErroControle> {
        let mut tx = self
            .abrir_transacao_padrao(ErroControle::BancoIndisponivel, ErroControle::ErroInterno)
            .await?;
        let ctx = contexto_broadcast(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroControle::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoAcao::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        let delivered_to = match controle
            .broadcast(pedido.corpo.scope, &pedido.corpo.message)
            .await
        {
            Ok(entregues) => entregues,
            Err(erro) => {
                let _ = tx.rollback().await;
                return Err(erro.into());
            }
        };

        let detalhe = json!({
            "scope": pedido.corpo.scope.para_json(),
            "delivered_to": delivered_to,
            "message_length": pedido.corpo.message.chars().count(),
            "trace_id": pedido.trace_id,
        })
        .to_string();
        let audit_id = sqlx::query_scalar::<_, i64>(
            r#"
            INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
            VALUES ('person', $1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(pedido.staff_person_id)
        .bind(ACAO_BROADCAST)
        .bind(pedido.corpo.scope.alvo())
        .bind(detalhe)
        .fetch_one(&mut *tx)
        .await
        .map_err(erro_sql)?;

        let resposta = RespostaBroadcast {
            delivered_to,
            audit_id,
        };
        concluir_idempotencia(
            &mut tx,
            &ctx,
            200,
            &resposta.para_json(),
            Some(audit_id as u64),
        )
        .await
        .map_err(ErroControle::from)?;
        tx.commit().await.map_err(|_| ErroControle::ErroInterno)?;
        Ok(ResultadoAcao::Executada(resposta))
    }
}

/// Reserva a chave; `Some` quando a ação já foi concluída e a resposta é replay.
async fn reservar_chave(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<Option<ResultadoKick>, ErroControle> {
    match iniciar_idempotencia(tx, ctx)
        .await
        .map_err(ErroControle::from)?
    {
        InicioSql::Replay { status, corpo } => Ok(Some(ResultadoAcao::Replay { status, corpo })),
        InicioSql::Executar => Ok(None),
    }
}

/// Fecha a chave como falha, confirma a transação e devolve o erro de domínio a propagar.
async fn recusar_e_fechar(
    mut tx: Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
    erro: ErroControle,
) -> Result<ErroControle, ErroControle> {
    falhar_idempotencia(&mut tx, ctx)
        .await
        .map_err(ErroControle::from)?;
    tx.commit().await.map_err(|_| ErroControle::ErroInterno)?;
    Ok(erro)
}

/// Conclui a chave com a resposta e confirma a transação do kick.
async fn concluir_e_confirmar(
    mut tx: Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
    resposta: RespostaKick,
) -> Result<ResultadoKick, ErroControle> {
    concluir_idempotencia(
        &mut tx,
        ctx,
        200,
        &resposta.para_json(),
        Some(resposta.audit_id as u64),
    )
    .await
    .map_err(ErroControle::from)?;
    tx.commit().await.map_err(|_| ErroControle::ErroInterno)?;
    Ok(ResultadoAcao::Executada(resposta))
}

/// Decisão do kick sobre a sessão travada: expulsar, ou o erro de contrato a devolver.
enum SessaoKick {
    /// Sessão existe e ainda não foi liberada.
    Viva {
        /// Grupo da instância dona da sessão.
        group_id: i16,
        /// Canal jogável da sessão.
        channel: i16,
    },
    /// Sessão ausente (`404`) ou já liberada (`409`).
    Recusada(ErroControle),
}

/// Lê a sessão `FOR UPDATE` e classifica o que o kick pode fazer com ela.
async fn carregar_sessao_viva(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoKick,
) -> Result<SessaoKick, ErroControle> {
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
    .bind(pedido.session_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql)?;

    match sessao {
        None => Ok(SessaoKick::Recusada(ErroControle::SessaoNaoEncontrada)),
        Some((_, _, Some(_))) => Ok(SessaoKick::Recusada(ErroControle::SessaoNaoViva)),
        Some((group_id, channel, None)) => Ok(SessaoKick::Viva { group_id, channel }),
    }
}

/// Marca a sessão como liberada pelo admin; `None` quando outra transação liberou antes.
async fn liberar_sessao(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoKick,
) -> Result<Option<String>, ErroControle> {
    let liberado = sqlx::query_scalar::<_, String>(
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
    .bind(pedido.session_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql)?;
    Ok(liberado)
}

/// Auditoria do kick, com grupo, canal e instante de liberação.
async fn auditar_kick(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoKick,
    group_id: i16,
    channel: i16,
    released_at: &str,
) -> Result<i64, ErroControle> {
    let detalhe = json!({
        "group_id": group_id,
        "channel": channel,
        "released_at": released_at,
        "trace_id": pedido.trace_id,
    })
    .to_string();
    sqlx::query_scalar::<_, i64>(
        r#"
            INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
            VALUES ('person', $1, $2, $3, $4)
            RETURNING id
            "#,
    )
    .bind(pedido.staff_person_id)
    .bind(ACAO_KICK)
    .bind(format!("session:{}", pedido.session_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql)
}

fn contexto_kick(pedido: &PedidoKick) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "POST",
        ROTA_KICK,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

fn contexto_broadcast(pedido: &PedidoBroadcast) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "POST",
        ROTA_BROADCAST,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

fn erro_sql(erro: sqlx::Error) -> ErroControle {
    match codigo_sql(&erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroControle::BancoIndisponivel,
        Some("55P03") => ErroControle::IdempotenciaEmExecucao,
        _ => ErroControle::ErroInterno,
    }
}
