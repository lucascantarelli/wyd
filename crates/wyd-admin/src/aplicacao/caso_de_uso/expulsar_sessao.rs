//! Caso de uso: expulsar a sessão.

use crate::aplicacao::porta::acoes::Acoes;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::bootstrap::banco::{PedidoKick, ResultadoKick};
use crate::dominio::controle::expulsao::{CorpoKick, IdSessao};
use crate::dominio::controle::ErroControle;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Sessão do caminho.
    pub sessao: IdSessao,
    /// Staff autenticado.
    pub staff: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa o kick.
pub async fn executar(
    acoes: &dyn Acoes,
    controle: &dyn ControleRemoto,
    entrada: Entrada,
) -> Result<ResultadoKick, ErroControle> {
    let corpo = CorpoKick::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoKick {
        session_id: entrada.sessao.valor(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.expulsar_sessao(controle, &pedido).await
}
