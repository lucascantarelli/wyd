//! Persistência da configuração de canal (ADM-06, C4 §4.3, `acoes.md` §3).
//!
//! A operação roda em uma transação `READ COMMITTED` de 2 s: reserva a chave de
//! idempotência, trava a linha de `game.server_channel`, atualiza capacidade,
//! manutenção, papel e `enabled`, grava `ops.audit_log` com `before`/`after` e
//! fecha a chave no mesmo `COMMIT`. Não existe `INSERT`: canal é dado de
//! instalação, e a rota só altera a linha que já existe.

use super::{
    codigo_sql, concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
    ResultadoAcao, CHAMADOR, PRAZO_TRANSACAO,
};
use crate::acoes::canal::{coordenadas_validas, CorpoCanal, ErroCanal, RespostaCanal};
use crate::idempotencia::ContextoIdempotencia;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

const ACAO_CANAL: &str = "admin.channel.update";
const ROTA_CANAL: &str = "/channels/{group_id}/{channel}";

/// Pedido de configuração de canal já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoCanal {
    /// Grupo da instalação, do caminho.
    pub group_id: i16,
    /// Canal jogável, do caminho.
    pub channel: i16,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoCanal,
}

/// Resultado da configuração de canal.
pub type ResultadoCanal = ResultadoAcao<RespostaCanal>;

impl Banco {
    /// Executa a configuração com idempotência, auditoria e rollback.
    ///
    /// Canal `0`, grupo/canal fora da faixa, capacidade negativa e papel
    /// inválido são recusados antes de abrir a transação. Linha ausente é
    /// `404`; erro de infraestrutura desfaz a transação inteira.
    pub async fn alterar_canal(&self, pedido: &PedidoCanal) -> Result<ResultadoCanal, ErroCanal> {
        if !coordenadas_validas(pedido.group_id as i64, pedido.channel as i64) {
            return Err(ErroCanal::RegraViolacao);
        }
        pedido.corpo.validar()?;
        match timeout(PRAZO_TRANSACAO, self.alterar_canal_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroCanal::ErroInterno),
        }
    }

    async fn alterar_canal_interno(
        &self,
        pedido: &PedidoCanal,
    ) -> Result<ResultadoCanal, ErroCanal> {
        let mut tx = self.abrir_transacao_canal().await?;
        let ctx = contexto_canal(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroCanal::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoAcao::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_canal(&mut tx, pedido).await {
            Ok(resposta) => {
                let corpo = resposta.para_json();
                if let Err(erro) = concluir_idempotencia(
                    &mut tx,
                    &ctx,
                    200,
                    &corpo,
                    Some(resposta.audit_id as u64),
                )
                .await
                {
                    let _ = tx.rollback().await;
                    return Err(ErroCanal::from(erro));
                }
                tx.commit().await.map_err(|_| ErroCanal::ErroInterno)?;
                Ok(ResultadoAcao::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroCanal::CanalNaoEncontrado | ErroCanal::RegraViolacao
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroCanal::from)?;
                tx.commit().await.map_err(|_| ErroCanal::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }

    async fn abrir_transacao_canal(&self) -> Result<Transaction<'_, Postgres>, ErroCanal> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| ErroCanal::BancoIndisponivel)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCanal::ErroInterno)?;
        sqlx::query("SET LOCAL statement_timeout = '2s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCanal::ErroInterno)?;
        sqlx::query("SET LOCAL lock_timeout = '1500ms'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCanal::ErroInterno)?;
        Ok(tx)
    }
}

fn contexto_canal(pedido: &PedidoCanal) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "PUT",
        ROTA_CANAL,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

async fn persistir_canal(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCanal,
) -> Result<RespostaCanal, ErroCanal> {
    let antes = sqlx::query_as::<_, (bool, Option<i32>, Option<bool>, Option<String>)>(
        r#"
        SELECT enabled, max_players, maintenance, role
          FROM game.server_channel
         WHERE group_id = $1 AND channel = $2
         FOR UPDATE
        "#,
    )
    .bind(pedido.group_id)
    .bind(pedido.channel)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_canal(&erro))?
    .ok_or(ErroCanal::CanalNaoEncontrado)?;

    let (enabled_antes, max_antes, maint_antes, role_antes) = antes;
    let max_antes = max_antes.ok_or(ErroCanal::RegraViolacao)?;
    let maint_antes = maint_antes.ok_or(ErroCanal::RegraViolacao)?;
    let role_antes = role_antes.ok_or(ErroCanal::RegraViolacao)?;
    let max_novo = pedido.corpo.max_players as i32;

    let depois = sqlx::query_as::<
        _,
        (
            String,
            String,
            bool,
            Option<i32>,
            Option<bool>,
            Option<String>,
            String,
            String,
        ),
    >(
        r#"
        UPDATE game.server_channel
           SET max_players = $3,
               maintenance = $4,
               role = $5,
               enabled = $6
         WHERE group_id = $1 AND channel = $2
         RETURNING host, status_url, enabled, max_players, maintenance, role, note,
                   to_char(updated_at AT TIME ZONE 'UTC',
                           'YYYY-MM-DD"T"HH24:MI:SS"Z"')
        "#,
    )
    .bind(pedido.group_id)
    .bind(pedido.channel)
    .bind(max_novo)
    .bind(pedido.corpo.maintenance)
    .bind(&pedido.corpo.role)
    .bind(pedido.corpo.enabled)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_canal(&erro))?
    .ok_or(ErroCanal::CanalNaoEncontrado)?;

    let (host, status_url, enabled, max_depois, maint_depois, role_depois, note, updated_at) =
        depois;
    let max_depois = max_depois.ok_or(ErroCanal::RegraViolacao)?;
    let maint_depois = maint_depois.ok_or(ErroCanal::RegraViolacao)?;
    let role_depois = role_depois.ok_or(ErroCanal::RegraViolacao)?;

    let detalhe = serde_json::json!({
        "before": {
            "max_players": max_antes,
            "maintenance": maint_antes,
            "role": role_antes,
            "enabled": enabled_antes,
        },
        "after": {
            "max_players": max_depois,
            "maintenance": maint_depois,
            "role": role_depois,
            "enabled": enabled,
        },
        "trace_id": pedido.trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.staff_person_id)
    .bind(ACAO_CANAL)
    .bind(format!("channel:{}:{}", pedido.group_id, pedido.channel))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_canal(&erro))?;

    Ok(RespostaCanal {
        group_id: pedido.group_id,
        channel: pedido.channel,
        host,
        status_url,
        enabled,
        max_players: max_depois,
        maintenance: maint_depois,
        role: role_depois,
        note,
        updated_at,
        audit_id,
    })
}

fn erro_sql_canal(erro: &sqlx::Error) -> ErroCanal {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroCanal::BancoIndisponivel,
        Some("23503") => ErroCanal::CanalNaoEncontrado,
        Some("23514") => ErroCanal::RegraViolacao,
        Some("55P03") => ErroCanal::IdempotenciaEmExecucao,
        _ => ErroCanal::ErroInterno,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contexto_usa_put_e_rota_modelo() {
        let pedido = PedidoCanal {
            group_id: 1,
            channel: 2,
            staff_person_id: 3,
            trace_id: "t".into(),
            chave: "chave-canal-0001".into(),
            corpo_json:
                r#"{"max_players":1000,"maintenance":false,"role":"normal","enabled":true}"#.into(),
            corpo: CorpoCanal {
                max_players: 1000,
                maintenance: false,
                role: "normal".into(),
                enabled: true,
            },
        };
        let ctx = contexto_canal(&pedido);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "PUT");
        assert_eq!(ctx.rota, ROTA_CANAL);
        assert_eq!(ctx.chave, "chave-canal-0001");
    }
}
