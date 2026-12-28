//! Estado de troca de moeda e item do personagem (`SaveCharacterTrade`).

use crate::modelo::personagem::ItemResumo;

/// Troca atômica de moeda e de um slot do inventário do personagem.
///
/// `coin_expected` e `expected_item` formam o CAS da transação: o adaptador
/// recusa com [`crate::porta::core_repository::StoreError::VersionConflict`] se o
/// saldo ou o slot no banco divergirem do esperado. Compra envia
/// `expected_item = None` e `after_item = Some`; venda envia o inverso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterTradeSave {
    /// Saldo de moeda lido antes da troca.
    pub coin_expected: i64,
    /// Saldo de moeda depois da troca.
    pub coin_after: i64,
    /// Slot do banco (`0`–`15` equipamento, `16`–`79` mochila).
    pub slot: u8,
    /// Item que deve existir no slot antes da troca; `None` exige slot vazio.
    pub expected_item: Option<ItemResumo>,
    /// Item que deve existir no slot depois da troca; `None` remove o item.
    pub after_item: Option<ItemResumo>,
}
