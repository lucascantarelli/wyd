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
        .fetch_optional(&mut *tx)
        .await
        .map_err(erro_sql)?;

        let Some((group_id, channel, liberada)) = sessao else {
            falhar_idempotencia(&mut tx, &ctx)
                .await
                .map_err(ErroControle::from)?;
            tx.commit().await.map_err(|_| ErroControle::ErroInterno)?;
            return Err(ErroControle::SessaoNaoEncontrada);
        };
        if liberada.is_some() {
            falhar_idempotencia(&mut tx, &ctx)
                .await
                .map_err(ErroControle::from)?;
            tx.commit().await.map_err(|_| ErroControle::ErroInterno)?;
            return Err(ErroControle::SessaoNaoViva);
        }

        if let Err(erro) = controle.kick(group_id, channel, pedido.session_id).await {
            let _ = tx.rollback().await;
            return Err(erro.into());
        }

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
        .fetch_optional(&mut *tx)
        .await
        .map_err(erro_sql)?;
        let Some(released_at) = liberado else {
            let _ = tx.rollback().await;
            return Err(ErroControle::SessaoNaoViva);
        };

        let detalhe = json!({
            "group_id": group_id,
            "channel": channel,
            "released_at": released_at,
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
        .bind(ACAO_KICK)
        .bind(format!("session:{}", pedido.session_id))
        .bind(detalhe)
        .fetch_one(&mut *tx)
        .await
        .map_err(erro_sql)?;

        let resposta = RespostaKick {
            session_id: pedido.session_id,
            released_at,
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
