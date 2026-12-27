//! Porta de persistência do avanço de quest do Campo de Treinamento.

use wyd_core::modelo::personagem::ItemResumo;

/// Mudança de um slot de `game.character_item` na transação da quest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlteracaoDeItem {
    /// Slot no banco (`0..=15` equipamento, `16..=79` mochila).
    pub slot: u8,
    /// Item que deve existir antes; `None` exige slot vazio.
    pub item_esperado: Option<ItemResumo>,
    /// Item que fica depois; `None` remove o item.
    pub item_resultante: Option<ItemResumo>,
}

/// Avanço de etapa da quest com as mudanças de item na mesma transação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlteracaoDeQuest {
    /// Etapas concluídas antes (`0` = sem linha).
    pub etapa_esperada: u8,
    /// Etapas concluídas depois.
    pub etapa_resultante: u8,
    /// Mudanças de itens da mochila/equipamento.
    pub itens: Vec<AlteracaoDeItem>,
}
