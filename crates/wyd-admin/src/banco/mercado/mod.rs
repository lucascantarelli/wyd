//! Persistência da custódia de item do mercado (ADM-10, C4 §4.9–§4.12).
//!
//! Cada operação move a instância entre `game.character_item` e
//! `game.market_escrow` e grava `ops.audit_log` na **mesma** transação. O ator
//! é a conta do jogador (`actor_kind = 'account'`), não staff. A chave de
//! idempotência é reservada e fechada nessa transação; replay não move o item
//! uma segunda vez.
//!
//! A organização é por operação: `custodia` (hold), `movimento` (entrega,
//! devolução e cancelamento) e `comum` (retrato do item, resultado genérico,
//! pedido de movimento e helpers de transação/erro).

mod comum;
mod custodia;
mod movimento;

pub use comum::{
    PedidoCancelamento, PedidoDevolucao, PedidoEntrega, PedidoMovimento, ResultadoAcao,
    ResultadoCustodia, ResultadoMovimento,
};
pub use custodia::PedidoCustodia;
