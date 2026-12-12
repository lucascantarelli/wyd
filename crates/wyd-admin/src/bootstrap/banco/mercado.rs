//! Custódia de item do mercado (`ADM-10`, C4 §4.9–§4.12).
//!
//! Cada operação move a instância entre `game.character_item` e
//! `game.market_escrow` e grava `ops.audit_log` na mesma transação. A partir da
//! W4 o SQL mora em `wyd_db::porta::mercado`; este módulo monta o pedido e
//! traduz o resultado para o contrato.

use super::{Banco, ResultadoAcao, PRAZO_TRANSACAO};
use crate::dominio::mercado::custodia::CorpoCustodia;
use crate::dominio::mercado::custodia::RespostaCustodia;
use crate::dominio::mercado::entrega::CorpoCancelamento;
use crate::dominio::mercado::entrega::CorpoDevolucao;
use crate::dominio::mercado::entrega::CorpoEntrega;
use crate::dominio::mercado::entrega::RespostaMovimento;
use crate::dominio::mercado::ErroMercado;
use tokio::time::timeout;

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

/// Pedido de uma operação sobre uma custódia já retida.
#[derive(Debug, Clone)]
pub struct PedidoMovimento<C> {
    /// Custódia alvo.
    pub escrow_id: i64,
    /// Conta do jogador (`X-Actor-Account-Id`).
    pub ator_conta_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: C,
}

/// Pedido de entrega ao comprador.
pub type PedidoEntrega = PedidoMovimento<CorpoEntrega>;
/// Pedido de devolução ao vendedor.
pub type PedidoDevolucao = PedidoMovimento<CorpoDevolucao>;
/// Pedido de cancelamento do anúncio.
pub type PedidoCancelamento = PedidoMovimento<CorpoCancelamento>;

/// Resultado de uma custódia.
pub type ResultadoCustodia = ResultadoAcao<RespostaCustodia>;
/// Resultado de entrega, devolução ou cancelamento.
pub type ResultadoMovimento = ResultadoAcao<RespostaMovimento>;

impl Banco {
    /// Executa a custódia com idempotência, auditoria e rollback.
    pub async fn custodiar(
        &self,
        pedido: &PedidoCustodia,
    ) -> Result<ResultadoCustodia, ErroMercado> {
        pedido.corpo.validar()?;
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::mercado::custodiar(
                self.pool().inner(),
                pedido.character_id,
                pedido.ator_conta_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
                pedido.corpo.slot as i16,
                pedido.corpo.expected_item_index,
                pedido.corpo.listing_ref,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::mercado::ResultadoMercadoDb::Executada(c))) => {
                Ok(ResultadoAcao::Executada(RespostaCustodia {
                    escrow_id: c.escrow_id,
                    state: c.state,
                    character_id: c.character_id,
                    item_index: c.item_index,
                    qty: c.qty,
                    refine: c.refine,
                    ancient: c.ancient,
                    gem_effect: c.gem_effect,
                    gem_value: c.gem_value,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::mercado::ResultadoMercadoDb::Replay { status, corpo })) => {
                Ok(ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_mercado(e)),
            Err(_) => Err(ErroMercado::ErroInterno),
        }
    }

    /// Executa a entrega com idempotência, auditoria e rollback.
    pub async fn entregar(
        &self,
        pedido: &PedidoEntrega,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        self.mover(
            pedido.escrow_id,
            pedido.ator_conta_id,
            &pedido.trace_id,
            &pedido.chave,
            &pedido.corpo_json,
            &pedido.corpo.expected_state,
            Some(pedido.corpo.character_id),
            None,
        )
        .await
    }

    /// Executa a devolução com idempotência, auditoria e rollback.
    pub async fn devolver(
        &self,
        pedido: &PedidoDevolucao,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        self.mover(
            pedido.escrow_id,
            pedido.ator_conta_id,
            &pedido.trace_id,
            &pedido.chave,
            &pedido.corpo_json,
            &pedido.corpo.expected_state,
            None,
            Some(&pedido.corpo.reason),
        )
        .await
    }

    /// Executa o cancelamento com idempotência, auditoria e rollback.
    pub async fn cancelar(
        &self,
        pedido: &PedidoCancelamento,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        self.mover(
            pedido.escrow_id,
            pedido.ator_conta_id,
            &pedido.trace_id,
            &pedido.chave,
            &pedido.corpo_json,
            &pedido.corpo.expected_state,
            None,
            None,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn mover(
        &self,
        escrow_id: i64,
        ator_conta_id: i64,
        trace_id: &str,
        chave: &str,
        corpo_json: &str,
        expected_state: &str,
        entrega: Option<i64>,
        motivo: Option<&str>,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        let futuro = async {
            if let Some(character_id) = entrega {
                mapear(
                    wyd_db::porta::mercado::entregar(
                        self.pool().inner(),
                        escrow_id,
                        ator_conta_id,
                        trace_id,
                        chave,
                        corpo_json,
                        expected_state,
                        character_id,
                    )
                    .await,
                )
            } else if let Some(reason) = motivo {
                mapear(
                    wyd_db::porta::mercado::devolver(
                        self.pool().inner(),
                        escrow_id,
                        ator_conta_id,
                        trace_id,
                        chave,
                        corpo_json,
                        expected_state,
                        reason,
                    )
                    .await,
                )
            } else {
                mapear(
                    wyd_db::porta::mercado::cancelar(
                        self.pool().inner(),
                        escrow_id,
                        ator_conta_id,
                        trace_id,
                        chave,
                        corpo_json,
                        expected_state,
                    )
                    .await,
                )
            }
        };
        match timeout(PRAZO_TRANSACAO, futuro).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroMercado::ErroInterno),
        }
    }
}

fn mapear(
    resultado: Result<
        wyd_db::porta::mercado::ResultadoMercadoDb<wyd_db::porta::mercado::MovimentoDb>,
        wyd_db::porta::mercado::ErroMercadoDb,
    >,
) -> Result<ResultadoMovimento, ErroMercado> {
    match resultado.map_err(map_erro_mercado)? {
        wyd_db::porta::mercado::ResultadoMercadoDb::Executada(c) => {
            Ok(ResultadoAcao::Executada(RespostaMovimento {
                escrow_id: c.escrow_id,
                state: c.state,
                slot: c.slot,
                audit_id: c.audit_id,
            }))
        }
        wyd_db::porta::mercado::ResultadoMercadoDb::Replay { status, corpo } => {
            Ok(ResultadoAcao::Replay { status, corpo })
        }
    }
}

fn map_erro_mercado(e: wyd_db::porta::mercado::ErroMercadoDb) -> ErroMercado {
    use wyd_db::porta::mercado::ErroMercadoDb as D;
    match e {
        D::BancoIndisponivel => ErroMercado::BancoIndisponivel,
        D::PersonagemNaoEncontrado => ErroMercado::PersonagemNaoEncontrado,
        D::CustodiaNaoEncontrada => ErroMercado::CustodiaNaoEncontrada,
        D::SlotVazio => ErroMercado::SlotVazio,
        D::ContaDivergente => ErroMercado::ContaDivergente,
        D::EstadoDivergente => ErroMercado::EstadoDivergente,
        D::ItemJaCustodiado => ErroMercado::ItemJaCustodiado,
        D::EstadoCustodia => ErroMercado::EstadoCustodia,
        D::InventarioCheio => ErroMercado::InventarioCheio,
        D::RegraViolacao => ErroMercado::RegraViolacao,
        D::IdempotenciaReusada => ErroMercado::IdempotenciaReusada,
        D::IdempotenciaEmExecucao => ErroMercado::IdempotenciaEmExecucao,
        D::ErroInterno => ErroMercado::ErroInterno,
    }
}
