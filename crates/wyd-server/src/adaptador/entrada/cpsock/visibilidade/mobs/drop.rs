//! Sorteio e entrega de drops ao matador.
//!
//! A chance segue `MobKilled.cpp:2758-2887` (`wyd_sim::dominio::drop`), incluindo o
//! grupo 8–11 e o consumo de RNG mesmo para itens descartados por índice. A entrega
//! vai direto para `Carry[64]` (`PutItem`), sem caixa no chão. Com fada de
//! auto-agrupamento em `Equip[13]` (3913/3914/3915), os itens da lista do 7662 se
//! juntam em pilhas de até 120 antes de ocupar um slot livre.

use wyd_core::dominio::combate::GeradorMsvc;
use wyd_core::modelo::adicionais::{empacotar, PAR_VAZIO};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::recompensa::CarryItemChange;
use wyd_sim::dominio::drop::{confirma_drop, ContextoDeDrop, SLOTS_DE_CARRY};
use wyd_sim::dominio::fadas::{auto_agrupa, bonus, PILHA_MAXIMA, SLOT_FAMILIAR};

use crate::dominio::basemob::{EF_AMOUNT, EF_SANC};
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::ItemNpc;

use super::MobEmCena;

fn item_do_drop(item: ItemNpc) -> ItemResumo {
    let mut qty = 1;
    let mut refine = 0;
    let mut extraidos = [false; 3];
    for (indice, par) in item.effects.iter().enumerate() {
        if par[0] == EF_AMOUNT && par[1] > 0 {
            qty = i32::from(par[1]);
            extraidos[indice] = true;
            break;
        }
    }
    for (indice, par) in item.effects.iter().enumerate() {
        if par[0] == EF_SANC && (1..=15).contains(&par[1]) && !extraidos[indice] {
            refine = par[1];
            extraidos[indice] = true;
            break;
        }
    }
    let mut restantes = Vec::with_capacity(2);
    for (indice, par) in item.effects.iter().copied().enumerate() {
        if !extraidos[indice] && par != [0, 0] && restantes.len() < 2 {
            restantes.push(par);
        }
    }
    let primeiro = restantes.first().copied().unwrap_or(PAR_VAZIO);
    let segundo = restantes.get(1).copied().unwrap_or(PAR_VAZIO);
    let flags = if primeiro == PAR_VAZIO && segundo == PAR_VAZIO {
        0
    } else {
        empacotar(primeiro, segundo)
    };
    ItemResumo {
        index: item.index,
        qty,
        refine,
        flags,
        ..ItemResumo::VAZIO
    }
}

fn drop_valido(index: i16, catalogo: &CatalogoDeLoja) -> bool {
    index > 390 && index != 454 && catalogo.contem(index)
}

fn slot_livre(carry: &[ItemResumo; SLOTS_DE_CARRY]) -> Option<usize> {
    carry
        .iter()
        .position(|item| item.index == 0 && item.qty == 0)
}

fn mesmo_item(guardado: &ItemResumo, novo: &ItemResumo) -> bool {
    guardado.index != 0
        && guardado.index == novo.index
        && guardado.refine == novo.refine
        && guardado.ancient == novo.ancient
        && guardado.gem_effect == novo.gem_effect
        && guardado.gem_value == novo.gem_value
        && guardado.flags == novo.flags
}

fn registrar(
    atacante: &mut PersonagemResumo,
    mudancas: &mut Vec<CarryItemChange>,
    slot: usize,
    antes: ItemResumo,
    depois: ItemResumo,
) {
    atacante.carry[slot] = depois;
    let slot_u8 = u8::try_from(slot).unwrap_or(0);
    if let Some(mudanca) = mudancas.iter_mut().find(|mudanca| mudanca.slot == slot_u8) {
        mudanca.after_item = Some(depois);
    } else {
        let expected_item = (antes.index != 0).then_some(antes);
        mudancas.push(CarryItemChange {
            slot: slot_u8,
            expected_item,
            after_item: Some(depois),
        });
    }
}

fn entregar(
    atacante: &mut PersonagemResumo,
    item: ItemResumo,
    fada: i16,
    mudancas: &mut Vec<CarryItemChange>,
) {
    if item.index <= 0 || item.qty <= 0 {
        return;
    }
    let mut restante = item;
    if auto_agrupa(fada, item.index) {
        for slot in 0..atacante.carry.len() {
            if restante.qty <= 0 {
                break;
            }
            let atual = atacante.carry[slot];
            if mesmo_item(&atual, &restante) && atual.qty < PILHA_MAXIMA {
                let mover = restante.qty.min(PILHA_MAXIMA - atual.qty);
                let depois = ItemResumo {
                    qty: atual.qty + mover,
                    ..atual
                };
                registrar(atacante, mudancas, slot, atual, depois);
                restante.qty -= mover;
            }
        }
        while restante.qty > 0 {
            let Some(slot) = slot_livre(&atacante.carry) else {
                break;
            };
            let mover = restante.qty.min(PILHA_MAXIMA);
            let depois = ItemResumo {
                qty: mover,
                ..restante
            };
            registrar(atacante, mudancas, slot, ItemResumo::VAZIO, depois);
            restante.qty -= mover;
        }
        return;
    }
    if let Some(slot) = slot_livre(&atacante.carry) {
        registrar(atacante, mudancas, slot, ItemResumo::VAZIO, restante);
    }
}

pub(super) fn sortear_itens(
    atacante: &mut PersonagemResumo,
    mob: &MobEmCena,
    rng: &mut GeradorMsvc,
    catalogo: &CatalogoDeLoja,
) -> Vec<CarryItemChange> {
    let fada = atacante.equip[SLOT_FAMILIAR].index;
    let contexto = ContextoDeDrop {
        bonus_jogador: bonus(fada).drop,
        ..ContextoDeDrop::default()
    };
    let mut mudancas = Vec::new();
    let mut grupo_escolhido = false;
    for (slot, item_npc) in mob.carry.iter().copied().enumerate() {
        if item_npc.index == 0 {
            continue;
        }
        if (8..=11).contains(&slot) && grupo_escolhido {
            continue;
        }
        let slot_u8 = u8::try_from(slot).unwrap_or(0);
        if !confirma_drop(slot_u8, mob.score.level, contexto, &mut || rng.proximo()) {
            continue;
        }
        if !drop_valido(item_npc.index, catalogo) {
            continue;
        }
        if (8..=10).contains(&slot) {
            grupo_escolhido = true;
        }
        entregar(atacante, item_do_drop(item_npc), fada, &mut mudancas);
    }
    mudancas
}

#[cfg(test)]
mod testes;
