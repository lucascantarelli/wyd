//! Persistência de imposto e preço (ADM-07, C4 §4.6/§4.7, `acoes.md` §6/§7).
//!
//! Cada operação roda em uma transação `READ COMMITTED` de 2 s: reserva a chave
//! de idempotência, trava a linha de `game.city` ou `game.item_price`, confere
//! os `expected_*`, atualiza o estado e grava `ops.audit_log` com before/after e
//! `trace_id` no mesmo `COMMIT`. Não existe `INSERT`: cidade e catálogo são
//! dados de instalação; alvo ausente responde `404` e a chave fica `failed`.

use super::{
    codigo_sql, concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
    ResultadoAcao, CHAMADOR, PRAZO_TRANSACAO,
};
use crate::acoes::economia::{
    CorpoImposto, CorpoPreco, ErroEconomia, RespostaImposto, RespostaPreco,
};
use crate::idempotencia::ContextoIdempotencia;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

const ACAO_IMPOSTO: &str = "admin.city.tax";
const ROTA_IMPOSTO: &str = "/cities/{code}/tax";
const ACAO_PRECO: &str = "admin.item.price";
const ROTA_PRECO: &str = "/items/{item_index}/prices/{npc_id}";

/// Pedido de imposto já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoImposto {
    /// Código da cidade, do caminho.
    pub code: String,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoImposto,
}

/// Resultado da alteração de imposto.
pub type ResultadoImposto = ResultadoAcao<RespostaImposto>;

/// Pedido de preço já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoPreco {
    /// Índice do item, do caminho.
    pub item_index: i32,
    /// NPC que pratica o preço, do caminho.
    pub npc_id: i32,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoPreco,
}

/// Resultado da alteração de preço.
pub type ResultadoPreco = ResultadoAcao<RespostaPreco>;

impl Banco {
    /// Executa a alteração de imposto com idempotência, auditoria e rollback.
    ///
    /// Alíquota fora de 0–10.000 é `422` antes de abrir a transação. Cidade
    /// ausente é `404`; `expected_tax_rate_bps` divergente é `409` e não
    /// escreve. Erro de infraestrutura desfaz a transação inteira.
    pub async fn alterar_imposto(
        &self,
        pedido: &PedidoImposto,
    ) -> Result<ResultadoImposto, ErroEconomia> {
        pedido.corpo.validar()?;
        match timeout(PRAZO_TRANSACAO, self.alterar_imposto_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroEconomia::ErroInterno),
        }
    }

    async fn alterar_imposto_interno(
        &self,
        pedido: &PedidoImposto,
    ) -> Result<ResultadoImposto, ErroEconomia> {
        let mut tx = self
            .abrir_transacao_padrao(ErroEconomia::BancoIndisponivel, ErroEconomia::ErroInterno)
            .await?;
        let ctx = contexto_imposto(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroEconomia::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoAcao::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_imposto(&mut tx, pedido).await {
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
                    return Err(ErroEconomia::from(erro));
                }
                tx.commit().await.map_err(|_| ErroEconomia::ErroInterno)?;
                Ok(ResultadoAcao::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroEconomia::CidadeNaoEncontrada
                        | ErroEconomia::EstadoDivergente
                        | ErroEconomia::RegraViolacao
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroEconomia::from)?;
                tx.commit().await.map_err(|_| ErroEconomia::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }

    /// Executa a alteração de preço com idempotência, auditoria e rollback.
    ///
    /// Preço negativo é `422` antes de abrir a transação. Par ausente é `404`;
    /// qualquer `expected_*` divergente é `409` e não escreve. Erro de
    /// infraestrutura desfaz a transação inteira.
    pub async fn alterar_preco(
        &self,
        pedido: &PedidoPreco,
    ) -> Result<ResultadoPreco, ErroEconomia> {
        pedido.corpo.validar()?;
        match timeout(PRAZO_TRANSACAO, self.alterar_preco_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroEconomia::ErroInterno),
        }
    }

    async fn alterar_preco_interno(
        &self,
        pedido: &PedidoPreco,
    ) -> Result<ResultadoPreco, ErroEconomia> {
        let mut tx = self
            .abrir_transacao_padrao(ErroEconomia::BancoIndisponivel, ErroEconomia::ErroInterno)
            .await?;
        let ctx = contexto_preco(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroEconomia::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoAcao::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_preco(&mut tx, pedido).await {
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
                    return Err(ErroEconomia::from(erro));
                }
                tx.commit().await.map_err(|_| ErroEconomia::ErroInterno)?;
                Ok(ResultadoAcao::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroEconomia::ItemNaoEncontrado
                        | ErroEconomia::EstadoDivergente
                        | ErroEconomia::RegraViolacao
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroEconomia::from)?;
                tx.commit().await.map_err(|_| ErroEconomia::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }
}

fn contexto_imposto(pedido: &PedidoImposto) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "PUT",
        ROTA_IMPOSTO,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

fn contexto_preco(pedido: &PedidoPreco) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "PUT",
        ROTA_PRECO,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

async fn persistir_imposto(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoImposto,
) -> Result<RespostaImposto, ErroEconomia> {
    let antes: Option<i32> =
        sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = $1 FOR UPDATE")
            .bind(&pedido.code)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|erro| erro_sql_economia(&erro))?;
    let antes = antes.ok_or(ErroEconomia::CidadeNaoEncontrada)?;

    if antes as i64 != pedido.corpo.expected_tax_rate_bps {
        return Err(ErroEconomia::EstadoDivergente);
    }

    let novo = pedido.corpo.tax_rate_bps as i32;
    let (code, tax_rate_bps, updated_at): (String, i32, String) = sqlx::query_as(
        r#"
        UPDATE game.city
           SET tax_rate_bps = $2
         WHERE code = $1
         RETURNING code, tax_rate_bps,
                   to_char(updated_at AT TIME ZONE 'UTC',
                           'YYYY-MM-DD"T"HH24:MI:SS"Z"')
        "#,
    )
    .bind(&pedido.code)
    .bind(novo)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_economia(&erro))?
    .ok_or(ErroEconomia::CidadeNaoEncontrada)?;

    let detalhe = serde_json::json!({
        "before": { "tax_rate_bps": antes },
        "after": { "tax_rate_bps": tax_rate_bps },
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
    .bind(ACAO_IMPOSTO)
    .bind(format!("city:{code}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_economia(&erro))?;

    Ok(RespostaImposto {
        code,
        tax_rate_bps,
        updated_at,
        audit_id,
    })
}

/// Alteração de preço: trava o par, grava o novo preço e audita.
async fn persistir_preco(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoPreco,
) -> Result<RespostaPreco, ErroEconomia> {
    let antes = travar_preco(tx, pedido).await?;
    let (buy_price, sell_price, updated_at) = gravar_preco(tx, pedido).await?;
    let audit_id = auditar_preco(tx, pedido, antes, (buy_price, sell_price)).await?;
    Ok(RespostaPreco {
        item_index: pedido.item_index,
        npc_id: pedido.npc_id,
        buy_price,
        sell_price,
        updated_at,
        audit_id,
    })
}

/// Trava o par `(item_index, npc_id)` e confere os dois `expected_*`.
async fn travar_preco(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoPreco,
) -> Result<(i64, i64), ErroEconomia> {
    let antes: Option<(i64, i64)> = sqlx::query_as(
        r#"
        SELECT buy_price, sell_price
          FROM game.item_price
         WHERE item_index = $1 AND npc_id = $2
         FOR UPDATE
        "#,
    )
    .bind(pedido.item_index)
    .bind(pedido.npc_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_economia(&erro))?;
    let (buy_antes, sell_antes) = antes.ok_or(ErroEconomia::ItemNaoEncontrado)?;

    if buy_antes != pedido.corpo.expected_buy_price
        || sell_antes != pedido.corpo.expected_sell_price
    {
        return Err(ErroEconomia::EstadoDivergente);
    }
    Ok((buy_antes, sell_antes))
}

/// Grava o novo preço e devolve o valor publicado com o `updated_at` em texto.
async fn gravar_preco(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoPreco,
) -> Result<(i64, i64, String), ErroEconomia> {
    sqlx::query_as(
        r#"
        UPDATE game.item_price
           SET buy_price = $3, sell_price = $4
         WHERE item_index = $1 AND npc_id = $2
         RETURNING buy_price, sell_price,
                   to_char(updated_at AT TIME ZONE 'UTC',
                           'YYYY-MM-DD"T"HH24:MI:SS"Z"')
        "#,
    )
    .bind(pedido.item_index)
    .bind(pedido.npc_id)
    .bind(pedido.corpo.buy_price)
    .bind(pedido.corpo.sell_price)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql_economia(&erro))?
    .ok_or(ErroEconomia::ItemNaoEncontrado)
}

/// Linha de auditoria do preço, com o antes/depois e o `trace_id`.
async fn auditar_preco(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoPreco,
    antes: (i64, i64),
    depois: (i64, i64),
) -> Result<i64, ErroEconomia> {
    let (buy_antes, sell_antes) = antes;
    let (buy_price, sell_price) = depois;
    let detalhe = serde_json::json!({
        "before": {
            "buy_price": buy_antes,
            "sell_price": sell_antes,
        },
        "after": {
            "buy_price": buy_price,
            "sell_price": sell_price,
        },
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
    .bind(ACAO_PRECO)
    .bind(format!("item:{}:{}", pedido.item_index, pedido.npc_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_economia(&erro))
}

fn erro_sql_economia(erro: &sqlx::Error) -> ErroEconomia {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroEconomia::BancoIndisponivel,
        Some("23514") => ErroEconomia::RegraViolacao,
        Some("55P03") => ErroEconomia::IdempotenciaEmExecucao,
        _ => ErroEconomia::ErroInterno,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contextos_usam_put_e_rotas_modelo() {
        let imposto = PedidoImposto {
            code: "armia".into(),
            staff_person_id: 1,
            trace_id: "t".into(),
            chave: "chave-imposto-0001".into(),
            corpo_json: r#"{"tax_rate_bps":500,"expected_tax_rate_bps":1000}"#.into(),
            corpo: CorpoImposto {
                tax_rate_bps: 500,
                expected_tax_rate_bps: 1000,
            },
        };
        let ctx = contexto_imposto(&imposto);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "PUT");
        assert_eq!(ctx.rota, ROTA_IMPOSTO);
        assert_eq!(ctx.chave, "chave-imposto-0001");

        let preco = PedidoPreco {
            item_index: 100,
            npc_id: 7,
            staff_person_id: 1,
            trace_id: "t".into(),
            chave: "chave-preco-0001".into(),
            corpo_json:
                r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":1000,"expected_sell_price":700}"#
                    .into(),
            corpo: CorpoPreco {
                buy_price: 1200,
                sell_price: 800,
                expected_buy_price: 1000,
                expected_sell_price: 700,
            },
        };
        let ctx = contexto_preco(&preco);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "PUT");
        assert_eq!(ctx.rota, ROTA_PRECO);
        assert_eq!(ctx.chave, "chave-preco-0001");
    }
}
