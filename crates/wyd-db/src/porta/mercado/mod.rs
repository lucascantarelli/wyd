//! Custódia de item do mercado (`ADM-10`, C4 §4.9–§4.12).
//!
//! Cada operação move a instância entre `game.character_item` e
//! `game.market_escrow` e grava `ops.audit_log` na mesma transação. O ator é a
//! conta do jogador (`actor_kind = 'account'`). A chave de idempotência é
//! reservada e fechada nessa transação; replay não move o item de novo.
//!
//! O módulo é dividido por responsabilidade: `comum` traz conexão, idempotência e
//! movimentação de slot; `custodia` cria a custódia; `entrega` entrega ao comprador;
//! `saida` devolve ou cancela. As funções públicas continuam em `crate::porta::mercado`.

mod comum;
mod custodia;
mod entrega;
mod saida;

pub use custodia::custodiar;
pub use entrega::entregar;
pub use saida::{cancelar, devolver};

const CHAMADOR: &str = "portal";
const METODO: &str = "POST";
const ACAO_CUSTODIA: &str = "admin.escrow.hold";
const ACAO_ENTREGA: &str = "admin.escrow.deliver";
const ACAO_DEVOLUCAO: &str = "admin.escrow.return";
const ACAO_CANCELAMENTO: &str = "admin.escrow.cancel";
const ROTA_CUSTODIA: &str = "/characters/{id}/escrow";
const ROTA_ENTREGA: &str = "/escrows/{id}/deliver";
const ROTA_DEVOLUCAO: &str = "/escrows/{id}/return";
const ROTA_CANCELAMENTO: &str = "/escrows/{id}/cancel";

/// Resultado de uma operação de mercado.
pub enum ResultadoMercadoDb<T> {
    /// A operação foi concluída nesta chamada.
    Executada(T),
    /// A chave de idempotência já tinha resposta: devolve o corpo gravado.
    Replay {
        /// Código HTTP da resposta original.
        status: u16,
        /// Corpo JSON da resposta original.
        corpo: String,
    },
}

/// Custódia criada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodiaDb {
    /// Identificador da custódia em `game.market_escrow`.
    pub escrow_id: i64,
    /// Estado atual da custódia.
    pub state: String,
    /// Personagem dono do item custodiado.
    pub character_id: i64,
    /// Índice do item no catálogo.
    pub item_index: i64,
    /// Quantidade de itens na pilha.
    pub qty: i64,
    /// Nível de refino do item.
    pub refine: i64,
    /// Indica se o item é ancião.
    pub ancient: bool,
    /// Efeito de gema aplicado.
    pub gem_effect: i64,
    /// Valor da gema aplicada.
    pub gem_value: i64,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Entrega, devolução ou cancelamento concluído.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovimentoDb {
    /// Identificador da custódia movimentada.
    pub escrow_id: i64,
    /// Estado da custódia depois do movimento.
    pub state: String,
    /// Slot do inventário que recebeu o item.
    pub slot: i64,
    /// Identificador da linha de auditoria criada.
    pub audit_id: i64,
}

/// Falha de uma operação de mercado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroMercadoDb {
    /// O banco recusou a conexão ou a permissão.
    BancoIndisponivel,
    /// O personagem pedido não existe.
    PersonagemNaoEncontrado,
    /// A custódia pedida não existe.
    CustodiaNaoEncontrada,
    /// O slot de origem está vazio.
    SlotVazio,
    /// A conta do chamador não é dona do personagem.
    ContaDivergente,
    /// O estado lido diverge do valor esperado.
    EstadoDivergente,
    /// O item já está em outra custódia.
    ItemJaCustodiado,
    /// A custódia não está no estado exigido pela operação.
    EstadoCustodia,
    /// O inventário de destino não tem slot livre.
    InventarioCheio,
    /// Uma restrição do banco foi violada.
    RegraViolacao,
    /// A chave já foi usada com outro corpo.
    IdempotenciaReusada,
    /// Outra chamada está em execução com a mesma chave.
    IdempotenciaEmExecucao,
    /// Falha inesperada de banco ou de serialização.
    ErroInterno,
}

#[cfg(test)]
mod testes;
