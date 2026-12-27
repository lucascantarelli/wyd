//! Tipos da porta de movimentação do baú da conta (`G-08`).
//!
//! O servidor passa ao adaptador os saldos e os itens esperados/resultantes; o
//! adaptador aplica o CAS (inclusive `flags` de item), incrementa
//! `game.character.version` e grava `flags` na mesma transação do contrato C4.

use wyd_core::modelo::personagem::ItemResumo;

/// Lugar lógico de um slot no movimento do baú.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalDeItem {
    /// Equipamento do personagem (`slot` em `0..=15`).
    Equipamento {
        /// Slot relativo ao equipamento.
        slot: u8,
    },
    /// Mochila do personagem (`slot` em `0..=59`).
    Mochila {
        /// Slot relativo à mochila.
        slot: u8,
    },
    /// Baú da conta (`slot` em `0..=127`).
    Bau {
        /// Slot relativo ao baú.
        slot: u8,
    },
}

/// Troca atômica de moeda entre personagem e baú, com CAS dos dois saldos.
///
/// O adaptador incrementa `game.character.version` na mesma transação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoedaDoBau {
    /// Moeda do personagem lida antes da operação.
    pub moeda_personagem_esperada: i64,
    /// Moeda do personagem depois da operação.
    pub moeda_personagem_resultante: i64,
    /// Moeda do baú lida antes da operação.
    pub moeda_bau_esperada: i64,
    /// Moeda do baú depois da operação.
    pub moeda_bau_resultante: i64,
}

/// Troca atômica de um item entre dois slots, com CAS dos dois lados.
///
/// `ItemResumo.flags` participa do CAS e da persistência, fora do fio; o
/// adaptador incrementa `game.character.version` na mesma transação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovimentoDoBau {
    /// Lugar e slot de origem.
    pub origem: LocalDeItem,
    /// Lugar e slot de destino.
    pub destino: LocalDeItem,
    /// Item esperado na origem antes da troca.
    pub origem_esperada: Option<ItemResumo>,
    /// Item resultante na origem depois da troca.
    pub origem_resultante: Option<ItemResumo>,
    /// Item esperado no destino antes da troca.
    pub destino_esperado: Option<ItemResumo>,
    /// Item resultante no destino depois da troca.
    pub destino_resultante: Option<ItemResumo>,
}
