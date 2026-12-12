//! Caso de uso: cancelar a custódia.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoMovimento, ResultadoMovimento};
use crate::dominio::mercado::custodia::IdCustodia;
use crate::dominio::mercado::entrega::CorpoCancelamento;
use crate::dominio::mercado::ErroMercado;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Custódia do caminho.
    pub custodia: IdCustodia,
    /// Conta do ator.
    pub ator: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa o movimento.
pub async fn executar(
    acoes: &dyn Acoes,
    entrada: Entrada,
) -> Result<ResultadoMovimento, ErroMercado> {
    let corpo = CorpoCancelamento::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoMovimento {
        escrow_id: entrada.custodia.valor(),
        ator_conta_id: entrada.ator,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.cancelar(&pedido).await
}
