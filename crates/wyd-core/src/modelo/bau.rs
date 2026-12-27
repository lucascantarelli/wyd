//! Tipos do baú da conta usados pelo contrato C4 (`SaveCargoCoin`/`SaveCargoItem`).
//!
//! O core só descreve o lugar lógico do item (`equipamento`, `mochila` ou `baú`),
//! a moeda esperada/resultante dos dois lados e os itens esperados/resultantes
//! dos dois slots; a conversão para `game.character_item`/`game.vault_item` e o
//! SQL ficam no adaptador. Os adaptadores incrementam `game.character.version`
//! na mesma transação e tratam `ItemResumo.flags` como metadado de persistência
//! (fora do fio).

use crate::modelo::personagem::ItemResumo;

/// Lugar lógico de um slot de item no movimento do baú.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LugarDeItem {
    /// Equipamento do personagem (`slot` em `0..=15`).
    Equip,
    /// Mochila do personagem (`slot` em `0..=59`).
    Carry,
    /// Baú da conta (`slot` em `0..=127`).
    Cargo,
}

/// Slot lógico de um movimento de item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalDeItem {
    /// Lugar do slot.
    pub lugar: LugarDeItem,
    /// Índice relativo ao lugar.
    pub slot: u8,
}

/// Troca atômica de moeda entre o personagem e o baú da conta.
///
/// Os quatro saldos formam o CAS da transação: o adaptador recusa com
/// [`crate::porta::core_repository::StoreError::VersionConflict`] se a moeda do
/// personagem ou a moeda do baú divergirem do esperado. O adaptador incrementa
/// `game.character.version` depois das escritas, na mesma transação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CargoCoinSave {
    /// Moeda do personagem lida antes da troca.
    pub coin_expected: i64,
    /// Moeda do personagem depois da troca.
    pub coin_after: i64,
    /// Moeda do baú lida antes da troca (`0` quando falta carteira).
    pub vault_coin_expected: i64,
    /// Moeda do baú depois da troca.
    pub vault_coin_after: i64,
}

/// Troca atômica de um item entre dois slots (inclusive o baú da conta).
///
/// Cada lado carrega o item esperado antes da troca e o item resultante depois;
/// `None` representa slot vazio. O adaptador confere os dois lados sob trava e
/// desfaz tudo se algum divergir. `ItemResumo.flags` faz parte do item
/// esperado/resultante e do CAS, sem ir no fio; o adaptador também incrementa
/// `game.character.version` na mesma transação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoItemMove {
    /// Lugar e slot de origem.
    pub origem: LocalDeItem,
    /// Lugar e slot de destino.
    pub destino: LocalDeItem,
    /// Item que deve existir na origem antes da troca.
    pub origem_esperada: Option<ItemResumo>,
    /// Item que deve existir na origem depois da troca.
    pub origem_resultante: Option<ItemResumo>,
    /// Item que deve existir no destino antes da troca.
    pub destino_esperado: Option<ItemResumo>,
    /// Item que deve existir no destino depois da troca.
    pub destino_resultante: Option<ItemResumo>,
}
