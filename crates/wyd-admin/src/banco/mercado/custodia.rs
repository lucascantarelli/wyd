//! Custódia (`hold`) de um item da mochila para o mercado.
//!
//! A linha sai de `game.character_item` com `DELETE ... RETURNING` porque o
//! papel `wyd_admin` não tem `UPDATE` nessa tabela; a mesma transação insere em
//! `game.market_escrow` e grava a auditoria.
//!
//! `persistir_custodia` só encadeia as fases: dono, item no slot, custódia repetida, retirada,
//! escrow e auditoria. Cada fase recusa com o erro de contrato que a rota já devolve.

use super::super::{
    concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
};
use super::comum::{com_prazo, contexto, erro_dominio, erro_sql_mercado, RetratoItem};
use crate::acoes::mercado::{CorpoCustodia, ErroMercado, RespostaCustodia};
use crate::banco::mercado::ResultadoCustodia;
use sqlx::{Postgres, Transaction};

const ACAO_CUSTODIA: &str = "admin.escrow.hold";
const ROTA_CUSTODIA: &str = "/characters/{id}/escrow";

/// Pedido de custódia já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoCustodia {
    /// Personagem de origem.
    pub character_id: i64,
    /// Conta do jogador (`X-Actor-Account-Id`).
    pub ator_conta_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoCustodia,
}

impl Banco {
    /// Executa a custódia com idempotência, auditoria e rollback.
    pub async fn custodiar(
        &self,
        pedido: &PedidoCustodia,
    ) -> Result<ResultadoCustodia, ErroMercado> {
        pedido.corpo.validar()?;
        com_prazo(self.custodiar_interno(pedido)).await
    }

    async fn custodiar_interno(
        &self,
        pedido: &PedidoCustodia,
    ) -> Result<ResultadoCustodia, ErroMercado> {
        let mut tx = self
            .abrir_transacao_padrao(ErroMercado::BancoIndisponivel, ErroMercado::ErroInterno)
            .await?;
        let ctx = contexto(ROTA_CUSTODIA, &pedido.chave, &pedido.corpo_json);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroMercado::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoCustodia::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_custodia(&mut tx, pedido).await {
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
                    return Err(ErroMercado::from(erro));
                }
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Ok(ResultadoCustodia::Executada(resposta))
            }
            Err(erro) if erro_dominio(&erro) => {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroMercado::from)?;
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }
}

/// Retira o item da mochila e o registra como custódia, devolvendo a resposta da rota.
async fn persistir_custodia(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
) -> Result<RespostaCustodia, ErroMercado> {
    conferir_dono(tx, pedido).await?;
    let item = item_do_slot(tx, pedido).await?;
    recusar_custodia_repetida(tx, pedido).await?;
    let retirado = retirar_item(tx, pedido, item.0).await?;
    let (escrow_id, state) = registrar_escrow(tx, pedido, &retirado).await?;
    let audit_id = auditar(tx, pedido, &retirado, escrow_id).await?;
    Ok(montar_resposta(
        pedido, &retirado, escrow_id, state, audit_id,
    ))
}

/// O personagem precisa existir e pertencer à conta do ator.
async fn conferir_dono(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
) -> Result<(), ErroMercado> {
    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(pedido.character_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(erro_sql_mercado)?;
    let conta = conta.ok_or(ErroMercado::PersonagemNaoEncontrado)?;
    if conta != pedido.ator_conta_id {
        return Err(ErroMercado::ContaDivergente);
    }
    Ok(())
}

/// Item do slot, conferido contra o `expected_item_index` do corpo.
async fn item_do_slot(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
) -> Result<RetratoItem, ErroMercado> {
    let item: Option<RetratoItem> = sqlx::query_as(
        "SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 AND slot = $2",
    )
    .bind(pedido.character_id)
    .bind(pedido.corpo.slot as i16)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?;
    let item = item.ok_or(ErroMercado::SlotVazio)?;
    if i64::from(item.0) != pedido.corpo.expected_item_index {
        return Err(ErroMercado::EstadoDivergente);
    }
    Ok(item)
}

/// O mesmo `listing_ref` não pode estar retido duas vezes.
async fn recusar_custodia_repetida(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
) -> Result<(), ErroMercado> {
    let ja_retido: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM game.market_escrow
          WHERE listing_ref = $1 AND state = 'retido'
          LIMIT 1",
    )
    .bind(pedido.corpo.listing_ref)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?;
    if ja_retido.is_some() {
        return Err(ErroMercado::ItemJaCustodiado);
    }
    Ok(())
}

/// `DELETE ... RETURNING` porque o papel de runtime não tem `UPDATE` na tabela.
async fn retirar_item(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
    item_index: i32,
) -> Result<RetratoItem, ErroMercado> {
    let removido: Option<RetratoItem> = sqlx::query_as(
        "DELETE FROM game.character_item
          WHERE character_id = $1 AND slot = $2 AND item_index = $3
          RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
    )
    .bind(pedido.character_id)
    .bind(pedido.corpo.slot as i16)
    .bind(item_index)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?;
    removido.ok_or(ErroMercado::SlotVazio)
}

/// Linha de `game.market_escrow` no estado `retido`, com a chave da idempotência.
async fn registrar_escrow(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
    item: &RetratoItem,
) -> Result<(i64, String), ErroMercado> {
    sqlx::query_as(
        r#"
        INSERT INTO game.market_escrow
               (character_id, item_index, qty, refine, ancient, gem_effect,
                gem_value, flags, state, listing_ref, idempotency_key)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'retido', $9, $10)
        RETURNING id, state
        "#,
    )
    .bind(pedido.character_id)
    .bind(item.0)
    .bind(item.1)
    .bind(item.2)
    .bind(item.3)
    .bind(item.4)
    .bind(item.5)
    .bind(item.6)
    .bind(pedido.corpo.listing_ref)
    .bind(&pedido.chave)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_mercado)
}

/// Auditoria da custódia, com o item retirado e o `listing_ref`.
async fn auditar(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoCustodia,
    item: &RetratoItem,
    escrow_id: i64,
) -> Result<i64, ErroMercado> {
    let detalhe = serde_json::json!({
        "item_index": item.0,
        "qty": item.1,
        "listing_ref": pedido.corpo.listing_ref,
        "escrow_id": escrow_id,
        "trace_id": pedido.trace_id,
    })
    .to_string();
    sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.ator_conta_id)
    .bind(ACAO_CUSTODIA)
    .bind(format!(
        "character:{}:slot:{}",
        pedido.character_id, pedido.corpo.slot
    ))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_mercado)
}

/// Resposta da rota com os campos do item retirado.
fn montar_resposta(
    pedido: &PedidoCustodia,
    item: &RetratoItem,
    escrow_id: i64,
    state: String,
    audit_id: i64,
) -> RespostaCustodia {
    RespostaCustodia {
        escrow_id,
        state,
        character_id: pedido.character_id,
        item_index: i64::from(item.0),
        qty: i64::from(item.1),
        refine: i64::from(item.2),
        ancient: item.3,
        gem_effect: i64::from(item.4),
        gem_value: i64::from(item.5),
        audit_id,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::banco::CHAMADOR;

    #[test]
    fn contexto_da_custodia_usa_rota_modelo_e_chamador() {
        let pedido = PedidoCustodia {
            character_id: 7,
            ator_conta_id: 42,
            trace_id: "t".into(),
            chave: "chave-custodia-0001".into(),
            corpo_json: r#"{"slot":12,"expected_item_index":1234,"listing_ref":5001}"#.into(),
            corpo: CorpoCustodia {
                slot: 12,
                expected_item_index: 1234,
                listing_ref: 5001,
            },
        };
        let ctx = contexto(ROTA_CUSTODIA, &pedido.chave, &pedido.corpo_json);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "POST");
        assert_eq!(ctx.rota, ROTA_CUSTODIA);
        assert_eq!(ctx.chave, "chave-custodia-0001");
    }
}
