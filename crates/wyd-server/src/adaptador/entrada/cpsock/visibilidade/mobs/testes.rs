use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_sim::dominio::drop::SLOTS_DE_CARRY;

use super::*;
use crate::dominio::comercio_npc::LinhaDeCatalogo;
use crate::dominio::npc::{ItemNpc, ScoreNpc};

fn mob() -> MobEmCena {
    MobEmCena {
        score: ScoreNpc {
            level: 1,
            ..ScoreNpc::default()
        },
        posicao: Ponto::novo(0, 0),
        hp: 1,
        exp_reward: 5_000,
        coin_reward: 0,
        carry: [ItemNpc::default(); SLOTS_DE_CARRY],
        vivo: true,
    }
}

fn personagem() -> PersonagemResumo {
    PersonagemResumo {
        level: 1,
        ..PersonagemResumo::default()
    }
}

fn atacante_com_fada(fada: i16) -> PersonagemResumo {
    let mut personagem = personagem();
    personagem.equip[13].index = fada;
    personagem
}

fn catalogo_com_grau(indice: i16, grade: i16) -> CatalogoDeLoja {
    CatalogoDeLoja::de_linhas(&[LinhaDeCatalogo {
        item_index: i32::from(indice),
        base_price: 100,
        compra_override: None,
        venda_override: None,
        volatil: false,
        grade,
    }])
    .expect("catálogo de teste")
}

#[test]
fn exp_base_sem_fada_usa_o_abate_padrao() {
    assert_eq!(
        exp_base(&personagem(), &mob(), &CatalogoDeLoja::default()),
        4_250
    );
}

#[test]
fn exp_base_soma_o_bonus_de_exp_da_fada_como_exp_bonus() {
    let catalogo = CatalogoDeLoja::default();
    assert_eq!(exp_base(&atacante_com_fada(3900), &mob(), &catalogo), 4_930);
    assert_eq!(exp_base(&atacante_com_fada(3915), &mob(), &catalogo), 5_015);
    assert_eq!(
        exp_base(&atacante_com_fada(3901), &mob(), &catalogo),
        4_250,
        "fada só de drop não altera a EXP"
    );
}

#[test]
fn exp_base_soma_dois_por_item_de_grau_7() {
    let mut atacante = personagem();
    atacante.equip[1].index = 1553;
    assert_eq!(
        exp_base(&atacante, &mob(), &catalogo_com_grau(1553, 7)),
        4_335
    );
    assert_eq!(
        exp_base(&atacante, &mob(), &catalogo_com_grau(1553, 3)),
        4_250,
        "grau diferente de 7 não soma EXP"
    );
    assert_eq!(
        exp_base(&atacante, &mob(), &CatalogoDeLoja::default()),
        4_250,
        "item fora do catálogo não tem grau"
    );
}

#[test]
fn exp_base_soma_dois_por_item_com_gema_coral() {
    let catalogo = CatalogoDeLoja::default();
    let mut atacante = personagem();
    atacante.equip[6].index = 591;
    atacante.equip[6].gem_effect = GEMA_CORAL;
    assert_eq!(exp_base(&atacante, &mob(), &catalogo), 4_335);
    for gema in [1, 2, 4] {
        atacante.equip[6].gem_effect = gema;
        assert_eq!(
            exp_base(&atacante, &mob(), &catalogo),
            4_250,
            "gema {gema} não soma EXP"
        );
    }
}

#[test]
fn exp_base_soma_fada_grau_7_e_gema_coral_no_mesmo_item() {
    let mut atacante = atacante_com_fada(3900);
    atacante.equip[1].index = 1553;
    atacante.equip[1].gem_effect = GEMA_CORAL;
    // ExpBonus 16 (fada) + 2 (grau 7) + 2 (Coral) = 20%.
    assert_eq!(
        exp_base(&atacante, &mob(), &catalogo_com_grau(1553, 7)),
        5_100
    );
}
