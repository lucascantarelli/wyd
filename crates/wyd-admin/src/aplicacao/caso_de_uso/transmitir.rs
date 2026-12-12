//! Caso de uso: publicar o broadcast.

use crate::aplicacao::porta::acoes::Acoes;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::bootstrap::banco::{PedidoBroadcast, ResultadoBroadcast};
use crate::dominio::controle::transmissao::CorpoBroadcast;
use crate::dominio::controle::ErroControle;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Staff autenticado.
    pub staff: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa o broadcast.
pub async fn executar(
    acoes: &dyn Acoes,
    controle: &dyn ControleRemoto,
    entrada: Entrada,
) -> Result<ResultadoBroadcast, ErroControle> {
    let corpo = CorpoBroadcast::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoBroadcast {
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.publicar_broadcast(controle, &pedido).await
}
