//! Caso de uso: configurar o canal.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoCanal, ResultadoCanal};
use crate::dominio::canal::configuracao::{
    coordenadas_validas, CoordenadaCanal, CorpoCanal, ErroCanal,
};

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Par `(grupo, canal)` do caminho.
    pub coordenada: CoordenadaCanal,
    /// Staff autenticado.
    pub staff: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa a configuração.
pub async fn executar(acoes: &dyn Acoes, entrada: Entrada) -> Result<ResultadoCanal, ErroCanal> {
    let corpo = CorpoCanal::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    if !coordenadas_validas(
        i64::from(entrada.coordenada.grupo()),
        i64::from(entrada.coordenada.canal()),
    ) {
        return Err(ErroCanal::RegraViolacao);
    }
    let pedido = PedidoCanal {
        group_id: entrada.coordenada.grupo(),
        channel: entrada.coordenada.canal(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.alterar_canal(&pedido).await
}
