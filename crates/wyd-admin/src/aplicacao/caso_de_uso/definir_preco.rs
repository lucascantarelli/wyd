//! Caso de uso: definir o preço do item.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{PedidoPreco, ResultadoPreco};
use crate::dominio::economia::preco::{CorpoPreco, IdNpc, IndiceItem};
use crate::dominio::economia::ErroEconomia;

/// Entrada já autenticada do caso de uso.
pub struct Entrada {
    /// Item do caminho.
    pub item: IndiceItem,
    /// NPC do caminho.
    pub npc: IdNpc,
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
pub async fn executar(acoes: &dyn Acoes, entrada: Entrada) -> Result<ResultadoPreco, ErroEconomia> {
    let corpo = CorpoPreco::de_json(&entrada.corpo_json)?;
    corpo.validar()?;
    let pedido = PedidoPreco {
        item_index: entrada.item.valor(),
        npc_id: entrada.npc.valor(),
        staff_person_id: entrada.staff,
        trace_id: entrada.trace,
        chave: entrada.chave,
        corpo_json: entrada.corpo_json,
        corpo,
    };
    acoes.alterar_preco(&pedido).await
}
