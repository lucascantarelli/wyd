//! Conversão de `ItemResumo` para o `STRUCT_ITEM` de 8 B do fio.

use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::StructItem;

use crate::dominio::basemob::{self, EF_AMOUNT, EF_SANC, KILL_MARK_EFFECTS, KILL_MARK_ITEM};

fn efeito_livre(effect: &mut [[u8; 2]; 3], par: [u8; 2]) {
    if let Some(slot) = effect
        .iter_mut()
        .find(|slot| **slot == [0, 0] || slot[0] == EF_SANC)
    {
        *slot = par;
    }
}

fn efeitos_do_item(item: ItemResumo) -> [[u8; 2]; 3] {
    let mut effect = [[0u8; 2]; 3];
    if item.qty > 1 {
        effect[0] = [EF_AMOUNT, u8::try_from(item.qty).unwrap_or(u8::MAX)];
    }
    if item.refine > 0 {
        efeito_livre(&mut effect, [EF_SANC, item.refine]);
    }
    if item.gem_effect > 0 {
        if effect[1][0] == 0 {
            effect[1] = [item.gem_effect, item.gem_value];
        } else {
            efeito_livre(&mut effect, [item.gem_effect, item.gem_value]);
        }
    }
    effect
}

fn item_para_wire_sem_rosto(item: ItemResumo) -> StructItem {
    if item.index == KILL_MARK_ITEM {
        return StructItem {
            index: item.index,
            effect: KILL_MARK_EFFECTS,
        };
    }
    StructItem {
        index: item.index,
        effect: efeitos_do_item(item),
    }
}

pub(super) fn item_para_wire(item: ItemResumo, slot: usize, classe: i16) -> StructItem {
    if item.index == KILL_MARK_ITEM {
        return StructItem {
            index: item.index,
            effect: KILL_MARK_EFFECTS,
        };
    }
    if slot == 0 {
        if let Some(classe) = basemob::classe_do_codigo(classe) {
            let rosto = basemob::BaseMob::rosto_da_classe(classe);
            let rosto_evoluido = basemob::BaseMob::rosto_da_classe_evoluida(classe);
            if item.index == rosto.index || item.index == rosto_evoluido.index {
                return StructItem {
                    index: item.index,
                    effect: rosto.effects,
                };
            }
        }
    }
    StructItem {
        index: item.index,
        effect: efeitos_do_item(item),
    }
}

fn bytes_do_wire(wire: StructItem) -> [u8; 8] {
    let mut bytes = [0u8; 8];
    bytes[..2].copy_from_slice(&wire.index.to_le_bytes());
    for (indice, par) in wire.effect.iter().enumerate() {
        let base = 2 + indice * 2;
        bytes[base] = par[0];
        bytes[base + 1] = par[1];
    }
    bytes
}

/// Serializa o `STRUCT_ITEM` de 8 B do item no slot informado.
pub(super) fn item_bytes(item: ItemResumo, slot: usize, classe: i16) -> [u8; 8] {
    bytes_do_wire(item_para_wire(item, slot, classe))
}

/// Serializa o item do baú sem o tratamento de rosto do slot 0 de equipamento.
pub(super) fn item_bytes_de_bau(item: ItemResumo) -> [u8; 8] {
    bytes_do_wire(item_para_wire_sem_rosto(item))
}
