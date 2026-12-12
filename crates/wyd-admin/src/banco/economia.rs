//! Persistência de imposto e preço (ADM-07, C4 §4.6/§4.7, `acoes.md` §6/§7).
//!
//! Cada operação roda em uma transação `READ COMMITTED` de 2 s: reserva a chave
//! de idempotência, trava a linha de `game.city` ou `game.item_price`, confere
//! os `expected_*`, atualiza o estado e grava `ops.audit_log` com before/after e
//! `trace_id` no mesmo `COMMIT`. Não existe `INSERT`: cidade e catálogo são
//! dados de instalação; alvo ausente responde `404` e a chave fica `failed`.
//!
//! A partir da W4 o SQL mora em `wyd_db::porta::economia`; este módulo só valida
//! a forma, monta o pedido e traduz o resultado.

use super::{Banco, ResultadoAcao, PRAZO_TRANSACAO};
use crate::dominio::economia::imposto::{CorpoImposto, RespostaImposto};
use crate::dominio::economia::preco::{CorpoPreco, RespostaPreco};
use crate::dominio::economia::ErroEconomia;
use tokio::time::timeout;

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
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::economia::alterar_imposto(
                self.pool().inner(),
                &pedido.code,
                pedido.staff_person_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
                pedido.corpo.tax_rate_bps,
                pedido.corpo.expected_tax_rate_bps,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::economia::ResultadoImpostoDb::Executada(c))) => {
                Ok(ResultadoAcao::Executada(RespostaImposto {
                    code: c.code,
                    tax_rate_bps: c.tax_rate_bps,
                    updated_at: c.updated_at,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::economia::ResultadoImpostoDb::Replay { status, corpo })) => {
                Ok(ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_economia(e)),
            Err(_) => Err(ErroEconomia::ErroInterno),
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
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::economia::alterar_preco(
                self.pool().inner(),
                pedido.item_index,
                pedido.npc_id,
                pedido.staff_person_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
                pedido.corpo.buy_price,
                pedido.corpo.sell_price,
                pedido.corpo.expected_buy_price,
                pedido.corpo.expected_sell_price,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::economia::ResultadoPrecoDb::Executada(c))) => {
                Ok(ResultadoAcao::Executada(RespostaPreco {
                    item_index: c.item_index,
                    npc_id: c.npc_id,
                    buy_price: c.buy_price,
                    sell_price: c.sell_price,
                    updated_at: c.updated_at,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::economia::ResultadoPrecoDb::Replay { status, corpo })) => {
                Ok(ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_economia(e)),
            Err(_) => Err(ErroEconomia::ErroInterno),
        }
    }
}

fn map_erro_economia(e: wyd_db::porta::economia::ErroEconomiaDb) -> ErroEconomia {
    match e {
        wyd_db::porta::economia::ErroEconomiaDb::BancoIndisponivel => {
            ErroEconomia::BancoIndisponivel
        }
        wyd_db::porta::economia::ErroEconomiaDb::CidadeNaoEncontrada => {
            ErroEconomia::CidadeNaoEncontrada
        }
        wyd_db::porta::economia::ErroEconomiaDb::ItemNaoEncontrado => {
            ErroEconomia::ItemNaoEncontrado
        }
        wyd_db::porta::economia::ErroEconomiaDb::EstadoDivergente => ErroEconomia::EstadoDivergente,
        wyd_db::porta::economia::ErroEconomiaDb::RegraViolacao => ErroEconomia::RegraViolacao,
        wyd_db::porta::economia::ErroEconomiaDb::IdempotenciaReusada => {
            ErroEconomia::IdempotenciaReusada
        }
        wyd_db::porta::economia::ErroEconomiaDb::IdempotenciaEmExecucao => {
            ErroEconomia::IdempotenciaEmExecucao
        }
        wyd_db::porta::economia::ErroEconomiaDb::ErroInterno => ErroEconomia::ErroInterno,
    }
}
