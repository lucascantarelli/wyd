//! Troca atômica de moeda e item do personagem no comércio de NPC.

use wyd_core::modelo::personagem::ItemResumo;

/// Troca atômica de moeda e de um slot do inventário, com CAS de saldo e item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrocaDePersonagem {
    /// Saldo lido antes da operação.
    pub moeda_esperada: i64,
    /// Saldo depois da operação.
    pub moeda_resultante: i64,
    /// Slot do banco (`0`–`15` equip, `16`–`79` mochila).
    pub slot: u8,
    /// Item que deve estar no slot antes; `None` exige slot vazio.
    pub item_esperado: Option<ItemResumo>,
    /// Item que fica no slot depois; `None` remove o item.
    pub item_resultante: Option<ItemResumo>,
}
