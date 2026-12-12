//! Caso de uso: reter o item em custódia.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoCustodia, ResultadoCustodia};
use crate::dominio::conta::identificador::IdPersonagem;
use crate::dominio::mercado::custodia::CorpoCustodia;
use crate::dominio::mercado::ErroMercado;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Personagem do caminho.
    pub personagem: IdPersonagem,
    /// Conta do ator.
    pub ator: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa a custódia.
pub async fn executar(
    acoes: &dyn Acoes,
    entrada: Entrada,
) -> Result<ResultadoCustodia, ErroMercado> {
    let corpo = CorpoCustodia::de_json(&entrada.corpo_json)?;
    let pedido = PedidoCustodia {
        character_id: entrada.personagem.valor(),
        ator_conta_id: entrada.ator,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.custodiar(&pedido).await
}
