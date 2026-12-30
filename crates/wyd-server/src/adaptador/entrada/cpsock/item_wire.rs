//! Conversão de `ItemResumo` para o `STRUCT_ITEM` de 8 B do fio.

use wyd_core::modelo::adicionais;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::StructItem;

use crate::dominio::basemob::{self, EF_AMOUNT, EF_SANC, KILL_MARK_EFFECTS, KILL_MARK_ITEM};

fn efeito_livre(effect: &mut [[u8; 2]; 3], par: [u8; 2]) {
    if let Some(slot) = effect.iter_mut().find(|slot| **slot == [0, 0]) {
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
    // `gem_effect`/`gem_value` são código de gema (0–4), não código `EF_*` do
    // cliente; enviar `[4, 10]` no fio virava `ef_hp +10` em todo item com gema.
    // A gema continua persistida e entra quando o efeito de fio for provado (`H`).
    for adicional in adicionais::desempacotar(item.flags) {
        if adicional != adicionais::PAR_VAZIO {
            efeito_livre(&mut effect, adicional);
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

#[cfg(test)]
mod testes {
    use super::*;

    fn item(refine: u8, flags: i32) -> ItemResumo {
        ItemResumo {
            index: 3604,
            qty: 1,
            refine,
            ancient: true,
            gem_effect: 4,
            gem_value: 10,
            flags,
        }
    }

    #[test]
    fn refino_alto_ocupa_o_primeiro_par_e_adicionais_os_seguintes() {
        let flags = adicionais::empacotar([adicionais::EF_DAMAGE, 30], [adicionais::EF_MAGIC, 10]);
        assert_eq!(
            efeitos_do_item(item(11, flags)),
            [
                [EF_SANC, 11],
                [adicionais::EF_DAMAGE, 30],
                [adicionais::EF_MAGIC, 10]
            ]
        );
    }

    #[test]
    fn gema_nao_e_enviada_como_ef_hp_e_pilha_mantem_quantidade() {
        let mut com_pilha = item(9, 0);
        com_pilha.qty = 120;
        assert_eq!(
            efeitos_do_item(com_pilha),
            [[EF_AMOUNT, 120], [EF_SANC, 9], [0, 0]]
        );
    }
}
