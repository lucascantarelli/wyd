//! Validação da oferta e montagem do plano atômico da troca ().

use std::collections::BTreeSet;

use crate::modelo::id::SessionId;
use crate::modelo::personagem::{ItemResumo, PersonagemResumo};
use crate::modelo::recompensa::CarryItemChange;
use crate::modelo::troca::{LadoDaTroca, TrocaEntrePersonagens};

use super::{ErroDeTroca, OfertaDeTroca, FLAG_ITEM_PRESO, SLOTS_DE_MOCHILA};

fn item_ocupado(item: &ItemResumo) -> bool {
    item.index != 0 || item.qty > 0
}

/// Valida a oferta contra o personagem: slots `0..64` sem repetição, item
/// presente na mochila, não preso, e moeda não negativa dentro do saldo.
///
/// # Errors
///
/// Devolve [`ErroDeTroca::OfertaInvalida`] quando algum critério falha.
pub fn validar_oferta(
    personagem: &PersonagemResumo,
    oferta: &OfertaDeTroca,
) -> Result<(), ErroDeTroca> {
    if oferta.moeda < 0 || oferta.moeda > personagem.coin {
        return Err(ErroDeTroca::OfertaInvalida);
    }
    if oferta.slots.len() > SLOTS_DE_MOCHILA {
        return Err(ErroDeTroca::OfertaInvalida);
    }
    let mut vistos = BTreeSet::new();
    for slot in &oferta.slots {
        let indice = usize::from(*slot);
        if indice >= SLOTS_DE_MOCHILA || !vistos.insert(*slot) {
            return Err(ErroDeTroca::OfertaInvalida);
        }
        let item = &personagem.carry[indice];
        if !item_ocupado(item) || item.flags & FLAG_ITEM_PRESO != 0 {
            return Err(ErroDeTroca::OfertaInvalida);
        }
    }
    Ok(())
}

/// Monta a transferência atômica dos dois personagens a partir das ofertas.
///
/// Os itens ofertados por cada lado são movidos para os primeiros slots livres
/// do outro lado depois de retirar a oferta dele; slots ocupados por item não
/// ofertado nunca são sobrescritos. O ouro é movido na mesma transação.
///
/// # Errors
///
/// Devolve [`ErroDeTroca`] quando uma oferta é inválida contra o personagem ou
/// o destino não tem espaço para todos os itens recebidos.
pub fn montar_troca(
    a: &PersonagemResumo,
    b: &PersonagemResumo,
    oferta_a: &OfertaDeTroca,
    oferta_b: &OfertaDeTroca,
) -> Result<TrocaEntrePersonagens, ErroDeTroca> {
    validar_oferta(a, oferta_a)?;
    validar_oferta(b, oferta_b)?;
    let mut final_a = a.carry;
    let mut final_b = b.carry;
    for slot in &oferta_a.slots {
        final_a[usize::from(*slot)] = ItemResumo::VAZIO;
    }
    for slot in &oferta_b.slots {
        final_b[usize::from(*slot)] = ItemResumo::VAZIO;
    }
    for slot in &oferta_b.slots {
        let item = b.carry[usize::from(*slot)];
        let livre = slot_livre(&final_a).ok_or(ErroDeTroca::SemEspaco)?;
        final_a[livre] = item;
    }
    for slot in &oferta_a.slots {
        let item = a.carry[usize::from(*slot)];
        let livre = slot_livre(&final_b).ok_or(ErroDeTroca::SemEspaco)?;
        final_b[livre] = item;
    }
    let mudancas_a = diferenca_de_slots(&a.carry, &final_a);
    let mudancas_b = diferenca_de_slots(&b.carry, &final_b);
    let moeda_a = a
        .coin
        .checked_sub(oferta_a.moeda)
        .and_then(|resto| resto.checked_add(oferta_b.moeda))
        .ok_or(ErroDeTroca::EstadoInvalido)?;
    let moeda_b = b
        .coin
        .checked_sub(oferta_b.moeda)
        .and_then(|resto| resto.checked_add(oferta_a.moeda))
        .ok_or(ErroDeTroca::EstadoInvalido)?;
    Ok(TrocaEntrePersonagens {
        a: LadoDaTroca {
            sessao: SessionId::novo(0),
            conta: a.account_id,
            personagem: a.character_id,
            moeda_esperada: a.coin,
            moeda_depois: moeda_a,
            itens: mudancas_a,
        },
        b: LadoDaTroca {
            sessao: SessionId::novo(0),
            conta: b.account_id,
            personagem: b.character_id,
            moeda_esperada: b.coin,
            moeda_depois: moeda_b,
            itens: mudancas_b,
        },
    })
}

fn slot_livre(carry: &[ItemResumo; SLOTS_DE_MOCHILA]) -> Option<usize> {
    carry
        .iter()
        .position(|item| item.index == 0 && item.qty == 0)
}

fn diferenca_de_slots(
    antes: &[ItemResumo; SLOTS_DE_MOCHILA],
    depois: &[ItemResumo; SLOTS_DE_MOCHILA],
) -> Vec<CarryItemChange> {
    antes
        .iter()
        .zip(depois)
        .enumerate()
        .filter(|(_, (antes, depois))| antes != depois)
        .map(|(indice, (antes, depois))| CarryItemChange {
            slot: u8::try_from(indice).unwrap_or(0),
            expected_item: item_ocupado(antes).then_some(*antes),
            after_item: item_ocupado(depois).then_some(*depois),
        })
        .collect()
}
