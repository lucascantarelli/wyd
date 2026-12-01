//! Peças compartilhadas pelas operações de custódia do mercado.
//!
//! O retrato do item, o resultado genérico e o pedido de movimento ficam aqui
//! para que `custodia` e `movimento` não dupliquem tipo nem contrato.

use super::super::{codigo_sql, Banco, CHAMADOR, PRAZO_TRANSACAO};
use crate::acoes::mercado::{
    CorpoCancelamento, CorpoDevolucao, CorpoEntrega, ErroMercado, RespostaCustodia,
    RespostaMovimento,
};
use crate::idempotencia::ContextoIdempotencia;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

/// Retrato de uma instância de item: índice, quantidade, refino, ancient,
/// efeito de gema, valor de gema e flags.
pub(super) type RetratoItem = (i32, i32, i16, bool, i16, i16, i32);

/// Resultado comum de uma ação de mercado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAcao<T> {
    /// A ação executou e foi auditada.
    Executada(T),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Resultado de uma custódia.
pub type ResultadoCustodia = ResultadoAcao<RespostaCustodia>;

/// Resultado de entrega, devolução ou cancelamento.
pub type ResultadoMovimento = ResultadoAcao<RespostaMovimento>;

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

impl Banco {
    /// Abre a transação de mercado com os mesmos limites do restante do crate.
    pub(super) async fn abrir_transacao_mercado(
        &self,
    ) -> Result<Transaction<'_, Postgres>, ErroMercado> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| ErroMercado::BancoIndisponivel)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroMercado::ErroInterno)?;
        sqlx::query("SET LOCAL statement_timeout = '2s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroMercado::ErroInterno)?;
        sqlx::query("SET LOCAL lock_timeout = '1500ms'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroMercado::ErroInterno)?;
        Ok(tx)
    }
}

/// Envolve a operação no deadline de transação do processo.
pub(super) async fn com_prazo<T, F>(futuro: F) -> Result<T, ErroMercado>
where
    F: std::future::Future<Output = Result<T, ErroMercado>>,
{
    match timeout(PRAZO_TRANSACAO, futuro).await {
        Ok(resultado) => resultado,
        Err(_) => Err(ErroMercado::ErroInterno),
    }
}

/// Erros de domínio que devem fechar a chave de idempotência como `failed`.
pub(super) fn erro_dominio(erro: &ErroMercado) -> bool {
    matches!(
        erro,
        ErroMercado::PersonagemNaoEncontrado
            | ErroMercado::CustodiaNaoEncontrada
            | ErroMercado::SlotVazio
            | ErroMercado::ContaDivergente
            | ErroMercado::EstadoDivergente
            | ErroMercado::ItemJaCustodiado
            | ErroMercado::EstadoCustodia
            | ErroMercado::InventarioCheio
            | ErroMercado::RegraViolacao
    )
}

/// Traduz erro SQL para o erro de domínio do mercado.
pub(super) fn erro_sql_mercado(erro: sqlx::Error) -> ErroMercado {
    match codigo_sql(&erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroMercado::BancoIndisponivel,
        Some("23503") => ErroMercado::PersonagemNaoEncontrado,
        Some("23514") => ErroMercado::RegraViolacao,
        Some("55P03") => ErroMercado::IdempotenciaEmExecucao,
        _ => ErroMercado::ErroInterno,
    }
}

/// Contexto de idempotência de uma operação de mercado.
pub(super) fn contexto(rota: &'static str, chave: &str, corpo_json: &str) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(CHAMADOR, "POST", rota, chave.to_string(), corpo_json)
}
