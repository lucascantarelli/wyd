use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::personagem::PersonagemResumo;

use super::*;
use crate::adaptador::entrada::cpsock::visibilidade::mobs::MobEmCena;
use crate::dominio::npc::ScoreNpc;

fn catalogo(indices: &[i32]) -> CatalogoDeLoja {
    let linhas: Vec<_> = indices
        .iter()
        .map(|indice| crate::dominio::comercio_npc::LinhaDeCatalogo {
            item_index: *indice,
            base_price: 100,
            compra_override: None,
            venda_override: None,
            volatil: false,
            grade: 0,
        })
        .collect();
    CatalogoDeLoja::de_linhas(&linhas).expect("catálogo de teste")
}

fn item_npc(index: i16, efeitos: [[u8; 2]; 3]) -> ItemNpc {
    ItemNpc {
        index,
        effects: efeitos,
    }
}

fn mob_com_carry<const N: usize>(carry: [(usize, ItemNpc); N]) -> MobEmCena {
    let mut slots = [ItemNpc::default(); SLOTS_DE_CARRY];
    for (slot, item) in carry {
        slots[slot] = item;
    }
    MobEmCena {
        score: ScoreNpc {
            level: 100,
            ..ScoreNpc::default()
        },
        posicao: wyd_core::modelo::posicao::Ponto::novo(0, 0),
        hp: 1,
        exp_reward: 0,
        coin_reward: 0,
        carry: slots,
        vivo: true,
    }
}

fn personagem() -> PersonagemResumo {
    PersonagemResumo {
        character_id: CharacterId::novo(1),
        account_id: AccountId::novo(1),
        level: 1,
        ..PersonagemResumo::default()
    }
}

#[test]
fn item_do_drop_preserva_refino_e_dois_adicionais_do_carry() {
    let item = item_do_drop(item_npc(591, [[71, 50], [71, 50], [43, 9]]));
    assert_eq!((item.index, item.qty, item.refine), (591, 1, 9));
    assert_eq!(
        wyd_core::modelo::adicionais::desempacotar(item.flags),
        [[71, 50], [71, 50]]
    );
}

#[test]
fn item_do_drop_preserva_efeito_de_grau_com_valor_zero() {
    let item = item_do_drop(item_npc(1870, [[103, 0], [0, 0], [0, 0]]));
    assert_eq!(
        wyd_core::modelo::adicionais::desempacotar(item.flags),
        [[103, 0], [0, 0]]
    );
}

#[test]
fn item_do_drop_extrai_quantidade_do_ef_amount() {
    let item = item_do_drop(item_npc(412, [[61, 10], [0, 0], [0, 0]]));
    assert_eq!((item.index, item.qty, item.flags), (412, 10, 0));
}

#[test]
fn slot_fallback_11_entrega_direto_no_primeiro_slot_livre() {
    let mut atacante = personagem();
    let mob = mob_com_carry([(11, item_npc(591, [[0, 0]; 3]))]);
    let mut rng = GeradorMsvc::novo(7);
    let mudancas = sortear_itens(&mut atacante, &mob, &mut rng, &catalogo(&[591]));
    assert_eq!(mudancas.len(), 1);
    assert_eq!(mudancas[0].slot, 0);
    assert_eq!(mudancas[0].expected_item, None);
    assert_eq!(atacante.carry[0].index, 591);
}

#[test]
fn grupos_8_a_11_entregam_no_maximo_um_item() {
    let catalog = catalogo(&[412, 413, 419]);
    let mob = mob_com_carry([
        (8, item_npc(412, [[0, 0]; 3])),
        (9, item_npc(413, [[0, 0]; 3])),
        (11, item_npc(419, [[0, 0]; 3])),
    ]);
    let semente = (0u32..)
        .find(|semente| {
            let mut rng = GeradorMsvc::novo(*semente);
            rng.proximo().is_multiple_of(4)
        })
        .expect("semente com roll do slot 8");
    let mut atacante = personagem();
    let mut rng = GeradorMsvc::novo(semente);
    let mudancas = sortear_itens(&mut atacante, &mob, &mut rng, &catalog);
    assert_eq!(mudancas.len(), 1);
    assert_eq!(atacante.carry[0].index, 412);
}

#[test]
fn fada_agrupa_item_em_pilha_mesmo_com_mochila_cheia() {
    let mut atacante = personagem();
    atacante.equip[13].index = 3914;
    for item in atacante.carry.iter_mut().skip(1) {
        item.index = 401;
        item.qty = 1;
    }
    atacante.carry[0] = ItemResumo {
        index: 412,
        qty: 100,
        ..ItemResumo::VAZIO
    };
    let mob = mob_com_carry([(11, item_npc(412, [[0, 0]; 3]))]);
    let mut rng = GeradorMsvc::novo(1);
    let mudancas = sortear_itens(&mut atacante, &mob, &mut rng, &catalogo(&[412]));
    assert_eq!(atacante.carry[0].qty, 101);
    assert_eq!(mudancas.len(), 1);
    assert_eq!(mudancas[0].slot, 0);
    assert_eq!(mudancas[0].expected_item.map(|item| item.qty), Some(100));
    assert_eq!(mudancas[0].after_item.map(|item| item.qty), Some(101));
}

#[test]
fn sem_fada_nao_agrupa_e_mochila_cheia_perde_o_drop() {
    let mut atacante = personagem();
    for item in atacante.carry.iter_mut() {
        item.index = 401;
        item.qty = 1;
    }
    atacante.carry[0] = ItemResumo {
        index: 412,
        qty: 100,
        ..ItemResumo::VAZIO
    };
    let mob = mob_com_carry([(11, item_npc(412, [[0, 0]; 3]))]);
    let mut rng = GeradorMsvc::novo(1);
    let mudancas = sortear_itens(&mut atacante, &mob, &mut rng, &catalogo(&[412]));
    assert!(mudancas.is_empty());
    assert_eq!(atacante.carry[0].qty, 100);
}

#[test]
fn fada_respeita_o_teto_de_120_e_cria_nova_pilha() {
    let mut atacante = personagem();
    atacante.equip[13].index = 3915;
    atacante.carry[0] = ItemResumo {
        index: 412,
        qty: 120,
        ..ItemResumo::VAZIO
    };
    let mob = mob_com_carry([(11, item_npc(412, [[0, 0]; 3]))]);
    let mut rng = GeradorMsvc::novo(1);
    let mudancas = sortear_itens(&mut atacante, &mob, &mut rng, &catalogo(&[412]));
    assert_eq!(mudancas.len(), 1);
    assert_eq!(mudancas[0].slot, 1);
    assert_eq!(atacante.carry[1].qty, 1);
}
