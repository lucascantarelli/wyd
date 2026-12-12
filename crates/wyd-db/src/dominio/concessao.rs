//! Aplicação idempotente de grant: fila, efeito e fechamento na mesma transação.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/repo/grants.md`. A chave do pedido é a da própria
//! `ops.delivery_queue`; o dreno **não** escreve `ops.idempotency_record` (`wyd_game` não tem
//! privilégio nela). Repetir a chave devolve [`ErroConcessao::Duplicate`] sem aplicar de novo.

use thiserror::Error;

/// Tipo de efeito do grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoConcessao {
    /// Entrega item a um personagem.
    Item,
    /// Credita ouro na carteira da conta.
    Gold,
    /// Soma nível a um personagem.
    Level,
}

/// Pedido de grant com a chave estável do BFF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoConcessao {
    /// Chave do pedido; repetir a mesma chave não aplica duas vezes.
    pub idempotency_key: String,
    /// Tipo do efeito.
    pub kind: TipoConcessao,
    /// Conta de destino do ouro, ou escopo opcional do item/nível.
    pub account_id: Option<i64>,
    /// Personagem de destino de item ou nível.
    pub character_id: Option<i64>,
    /// Índice do item no catálogo do cliente.
    pub item_index: Option<i32>,
    /// Quantidade do item.
    pub qty: Option<i32>,
    /// Ouro a creditar.
    pub amount: Option<i64>,
    /// Níveis a somar.
    pub level_delta: Option<i32>,
}

impl PedidoConcessao {
    /// Grant de item para um personagem.
    #[must_use]
    pub fn item(
        idempotency_key: impl Into<String>,
        character_id: i64,
        item_index: i32,
        qty: i32,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: TipoConcessao::Item,
            account_id: None,
            character_id: Some(character_id),
            item_index: Some(item_index),
            qty: Some(qty),
            amount: None,
            level_delta: None,
        }
    }

    /// Grant de ouro para uma conta.
    #[must_use]
    pub fn gold(idempotency_key: impl Into<String>, account_id: i64, amount: i64) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: TipoConcessao::Gold,
            account_id: Some(account_id),
            character_id: None,
            item_index: None,
            qty: None,
            amount: Some(amount),
            level_delta: None,
        }
    }

    /// Grant de nível para um personagem.
    #[must_use]
    pub fn level(idempotency_key: impl Into<String>, character_id: i64, delta: i32) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: TipoConcessao::Level,
            account_id: None,
            character_id: Some(character_id),
            item_index: None,
            qty: None,
            amount: None,
            level_delta: Some(delta),
        }
    }
}

/// Regra que recusou o grant antes de qualquer efeito.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ViolacaoConcessao {
    /// O pedido não carrega os campos que o `kind` exige.
    #[error("pedido de grant incoerente com o tipo")]
    InvalidRequest,
    /// O personagem não existe.
    #[error("personagem do grant não existe")]
    CharacterMissing,
    /// O personagem foi excluído.
    #[error("personagem do grant foi excluído")]
    CharacterDeleted,
    /// A conta do destino está bloqueada.
    #[error("conta do grant está bloqueada")]
    AccountBlocked,
    /// A conta não existe.
    #[error("conta do grant não existe")]
    AccountMissing,
    /// A conta está fechada.
    #[error("conta do grant está fechada")]
    AccountClosed,
    /// Os 80 slots da mochila estão ocupados.
    #[error("mochila sem slot livre")]
    InventoryFull,
    /// O ouro passaria do teto de 32 bits da carteira.
    #[error("ouro passaria do teto da carteira")]
    BalanceOverflow,
    /// O nível passaria do teto de 400 do schema.
    #[error("nível passaria do teto de 400")]
    LevelOverflow,
}

/// Falha da aplicação do grant.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErroConcessao {
    /// A chave já foi fechada por uma aplicação anterior.
    #[error("grant já aplicado (entrega {delivery_id})")]
    Duplicate {
        /// Linha da fila que guarda a chave.
        delivery_id: i64,
    },
    /// O pedido ou o destino não passam na regra; nada foi gravado.
    #[error("grant inválido: {0}")]
    Invalid(ViolacaoConcessao),
    /// O driver ou a conexão não confirmaram a operação.
    #[error("banco indisponível: {detail}")]
    Unavailable {
        /// Diagnóstico do driver, com DSN redigida.
        detail: String,
    },
}

/// Resultado de uma aplicação bem-sucedida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReciboConcessao {
    /// Linha da fila que guarda a chave.
    pub delivery_id: i64,
    /// `true` quando a chave já existia e a linha foi reivindicada agora.
    pub replayed: bool,
}

/// Efeito resolvido, usado também pelo dreno.
pub(crate) enum Effect {
    Item {
        character_id: i64,
        item_index: i32,
        qty: i32,
    },
    Gold {
        account_id: i64,
        amount: i64,
    },
    Level {
        character_id: i64,
        delta: i32,
    },
}
