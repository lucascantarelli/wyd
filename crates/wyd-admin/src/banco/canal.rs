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
        let mut tx = self
            .abrir_transacao_padrao(ErroCanal::BancoIndisponivel, ErroCanal::ErroInterno)
            .await?;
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

/// Linha de `game.server_channel` antes da atualização.
struct CanalAntes {
    /// `enabled` atual.
    enabled: bool,
    /// Capacidade atual.
    max_players: i32,
    /// Manutenção atual.
    maintenance: bool,
    /// Papel atual.
    role: String,
}

/// Linha de `game.server_channel` depois da atualização.
struct CanalDepois {
    /// Host anunciado.
    host: String,
    /// URL de status.
    status_url: String,
    /// `enabled` gravado.
    enabled: bool,
    /// Capacidade gravada.
    max_players: i32,
    /// Manutenção gravada.
    maintenance: bool,
    /// Papel gravado.
    role: String,
    /// Nota da instalação.
    note: String,
    /// Instante da atualização, em ISO-8601 UTC.
    updated_at: String,
}

async fn persistir_canal(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCanal,
) -> Result<RespostaCanal, ErroCanal> {
    let antes = ler_canal_antes(tx, pedido).await?;
    let depois = atualizar_canal(tx, pedido).await?;
    let audit_id = auditar_canal(tx, pedido, &antes, &depois).await?;
    Ok(montar_resposta(pedido, depois, audit_id))
}

/// Trava a linha do canal e devolve o estado anterior auditável.
async fn ler_canal_antes(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCanal,
) -> Result<CanalAntes, ErroCanal> {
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

    let (enabled, max_players, maintenance, role) = antes;
    Ok(CanalAntes {
        enabled,
        max_players: max_players.ok_or(ErroCanal::RegraViolacao)?,
        maintenance: maintenance.ok_or(ErroCanal::RegraViolacao)?,
        role: role.ok_or(ErroCanal::RegraViolacao)?,
    })
}

/// Aplica capacidade, manutenção, papel e `enabled`, devolvendo a linha gravada.
async fn atualizar_canal(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCanal,
) -> Result<CanalDepois, ErroCanal> {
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
    .bind(pedido.corpo.max_players as i32)
    .bind(pedido.corpo.maintenance)
    .bind(&pedido.corpo.role)
    .bind(pedido.corpo.enabled)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_canal(&erro))?
    .ok_or(ErroCanal::CanalNaoEncontrado)?;

    let (host, status_url, enabled, max_players, maintenance, role, note, updated_at) = depois;
    Ok(CanalDepois {
        host,
        status_url,
        enabled,
        max_players: max_players.ok_or(ErroCanal::RegraViolacao)?,
        maintenance: maintenance.ok_or(ErroCanal::RegraViolacao)?,
        role: role.ok_or(ErroCanal::RegraViolacao)?,
        note,
        updated_at,
    })
}

/// Grava a trilha `before`/`after` do canal e devolve o `audit_id`.
async fn auditar_canal(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCanal,
    antes: &CanalAntes,
    depois: &CanalDepois,
) -> Result<i64, ErroCanal> {
    let detalhe = serde_json::json!({
        "before": {
            "max_players": antes.max_players,
            "maintenance": antes.maintenance,
            "role": antes.role,
            "enabled": antes.enabled,
        },
        "after": {
            "max_players": depois.max_players,
            "maintenance": depois.maintenance,
            "role": depois.role,
            "enabled": depois.enabled,
        },
        "trace_id": pedido.trace_id,
        "note": pedido.corpo.note,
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
    .bind(ACAO_CANAL)
    .bind(format!("channel:{}:{}", pedido.group_id, pedido.channel))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_canal(&erro))
}

/// Monta a resposta pública a partir da linha gravada.
fn montar_resposta(pedido: &PedidoCanal, depois: CanalDepois, audit_id: i64) -> RespostaCanal {
    RespostaCanal {
        group_id: pedido.group_id,
        channel: pedido.channel,
        host: depois.host,
        status_url: depois.status_url,
        enabled: depois.enabled,
        max_players: depois.max_players,
        maintenance: depois.maintenance,
        role: depois.role,
        note: depois.note,
        updated_at: depois.updated_at,
        audit_id,
    }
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
                note: None,
            },
        };
        let ctx = contexto_canal(&pedido);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "PUT");
        assert_eq!(ctx.rota, ROTA_CANAL);
        assert_eq!(ctx.chave, "chave-canal-0001");
    }
}
