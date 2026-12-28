//! Item de morte 753/1726 em `Equip[13]`: a carga mora em `EF_SANC`.
//!
//! Fonte: `MobKilled.cpp:3483-3499` (referência OpenWYD; `H` no cliente 7662). A
//! carga é persistida em `ItemResumo.refine` e serializada como `EF_SANC` no
//! `STRUCT_ITEM` do fio (`item_wire`). A cada morte a carga cai um ponto; quando
//! zera, o slot é limpo. A mudança é gravada no mesmo `SaveCharacterReward` do
//! respawn.

use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::recompensa::EquipItemChange;

/// Índices do item de morte que usa a carga em `EF_SANC`.
pub const ITENS_DE_MORTE: [i16; 2] = [753, 1726];
/// Slot de equipamento do item de morte (`Equip[13]`, slot Familiar).
pub const SLOT_ITEM_DE_MORTE: usize = 13;

/// Mudança do item de morte (`Equip[13]`) na morte: decrementa a carga ou limpa o item.
///
/// `expected_item` traz o item atual; `after_item` é `None` quando a carga zerou
/// (o slot é limpo). Retorna `None` quando o slot 13 não contém 753/1726.
#[must_use]
pub fn mudanca_do_item_de_morte(equip: &[ItemResumo; 16]) -> Option<EquipItemChange> {
    let antes = equip[SLOT_ITEM_DE_MORTE];
    if !ITENS_DE_MORTE.contains(&antes.index) {
        return None;
    }
    let depois = match antes.refine {
        0 | 1 => None,
        carga => Some(ItemResumo {
            refine: carga - 1,
            ..antes
        }),
    };
    Some(EquipItemChange {
        slot: u8::try_from(SLOT_ITEM_DE_MORTE).unwrap_or(0),
        expected_item: Some(antes),
        after_item: depois,
    })
}

/// Aplica no resumo em cena a mudança de `Equip[13]` persistida no respawn.
pub fn aplicar_item_de_morte(equip: &mut [ItemResumo; 16], mudanca: &EquipItemChange) {
    if let Some(slot) = equip.get_mut(usize::from(mudanca.slot)) {
        *slot = mudanca.after_item.unwrap_or(ItemResumo::VAZIO);
    }
}
