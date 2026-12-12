//! Caso de uso: moderar a conta.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoModeracao, ResultadoModeracao};
use crate::dominio::conta::identificador::IdConta;
use crate::dominio::moderacao::acao::CorpoModeracao;
use crate::dominio::moderacao::ErroModeracao;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Conta alvo.
    pub conta: IdConta,
    /// Staff autenticado.
    pub staff: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa a moderação.
pub async fn executar(
    acoes: &dyn Acoes,
    entrada: Entrada,
) -> Result<ResultadoModeracao, ErroModeracao> {
    let corpo = CorpoModeracao::de_json(&entrada.corpo_json)?;
    let pedido = PedidoModeracao {
        conta_id: entrada.conta.valor(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.moderar(&pedido).await
}
