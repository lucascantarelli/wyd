//! Caso de uso: ajustar a carteira.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoAjuste, ResultadoAjuste};
use crate::dominio::carteira::ajuste::CorpoAjuste;
use crate::dominio::carteira::ErroCarteira;
use crate::dominio::conta::identificador::IdConta;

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

/// Executa o ajuste.
pub async fn executar(
    acoes: &dyn Acoes,
    entrada: Entrada,
) -> Result<ResultadoAjuste, ErroCarteira> {
    let corpo = CorpoAjuste::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoAjuste {
        conta_id: entrada.conta.valor(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.ajustar_carteira(&pedido).await
}
