//! Caso de uso: definir o imposto da cidade.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoImposto, ResultadoImposto};
use crate::dominio::economia::imposto::{CodigoCidade, CorpoImposto};
use crate::dominio::economia::ErroEconomia;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Cidade do caminho.
    pub cidade: CodigoCidade,
    /// Staff autenticado.
    pub staff: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa a definição.
pub async fn executar(
    acoes: &dyn Acoes,
    entrada: Entrada,
) -> Result<ResultadoImposto, ErroEconomia> {
    let corpo = CorpoImposto::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoImposto {
        code: entrada.cidade.valor().to_string(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.alterar_imposto(&pedido).await
}
