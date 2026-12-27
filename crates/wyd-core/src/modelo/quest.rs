//! Tipos da quest do Campo de Treinamento usados no contrato C4 (`SaveCharacterQuest`).

use crate::modelo::personagem::ItemResumo;

/// Código da quest no banco (`game.character_quest.quest_code`).
pub const QUEST_CAMPO_DE_TREINAMENTO: &str = "campo_de_treinamento";
/// Maior slot de `game.character_item` (`0..=15` equipamento, `16..=79` mochila).
pub const MAX_SLOT_QUEST: u8 = 79;

/// Mudança com CAS de um slot de `game.character_item` durante a quest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemQuestSave {
    /// Slot no banco (`0..=79`).
    pub slot: u8,
    /// Item que deve existir antes; `None` exige slot vazio.
    pub esperado: Option<ItemResumo>,
    /// Item que fica depois; `None` remove o item.
    pub resultado: Option<ItemResumo>,
}

/// Avanço de uma etapa da quest com as mudanças de item na mesma transação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterQuestSave {
    /// Código da quest.
    pub quest_code: String,
    /// Etapas concluídas antes (`0` = sem linha em `game.character_quest`).
    pub etapa_esperada: u8,
    /// Etapas concluídas depois (`etapa_esperada + 1`, em `1..=4`).
    pub etapa_resultante: u8,
    /// Mudanças de itens da mochila/equipamento.
    pub itens: Vec<ItemQuestSave>,
}
