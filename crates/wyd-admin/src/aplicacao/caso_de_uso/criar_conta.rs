//! Caso de uso: provisionar a conta de jogo.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoConta, ResultadoConta};
use crate::dominio::conta::cadastro::CorpoConta;
use crate::dominio::conta::ErroConta;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Pessoa autenticada pelo BFF.
    pub pessoa: i64,
    /// `trace_id` da requisição.
    pub trace: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto da requisição.
    pub corpo_json: String,
}

/// Executa o provisionamento.
pub async fn executar(acoes: &dyn Acoes, entrada: Entrada) -> Result<ResultadoConta, ErroConta> {
    let corpo = CorpoConta::de_json(&entrada.corpo_json)?;
    if corpo.person_id != entrada.pessoa {
        return Err(ErroConta::PessoaInvalida);
    }
    corpo.validar()?;
    let pedido = PedidoConta {
        person_id: entrada.pessoa,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.criar_conta(&pedido).await
}
