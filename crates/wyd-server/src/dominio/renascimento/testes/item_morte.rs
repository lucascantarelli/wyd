//! Testes puros do item de morte 753/1726 em `Equip[13]`.

use super::super::*;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};

#[test]
fn item_de_morte_753_1726_em_equip_13_decrementa_e_limpa_ao_zerar() {
    let mut equip = [ItemResumo::VAZIO; 16];
    equip[SLOT_ITEM_DE_MORTE] = ItemResumo {
        index: 753,
        qty: 1,
        refine: 2,
        ..ItemResumo::VAZIO
    };
    let mudanca = mudanca_do_item_de_morte(&equip).expect("item de morte 753");
    assert_eq!(mudanca.slot, 13);
    assert_eq!(mudanca.expected_item.map(|item| item.refine), Some(2));
    let depois = mudanca.after_item.expect("carga restante");
    assert_eq!((depois.index, depois.refine), (753, 1));
    aplicar_item_de_morte(&mut equip, &mudanca);
    assert_eq!((equip[13].index, equip[13].refine), (753, 1));

    equip[13] = ItemResumo {
        index: 1726,
        qty: 1,
        refine: 1,
        ..ItemResumo::VAZIO
    };
    let mudanca = mudanca_do_item_de_morte(&equip).expect("item de morte 1726");
    assert_eq!(mudanca.after_item, None, "carga zerou: item limpo");
    aplicar_item_de_morte(&mut equip, &mudanca);
    assert_eq!(equip[13], ItemResumo::VAZIO);

    equip[13] = ItemResumo {
        index: 1726,
        qty: 1,
        refine: 0,
        ..ItemResumo::VAZIO
    };
    assert_eq!(
        mudanca_do_item_de_morte(&equip).and_then(|mudanca| mudanca.after_item),
        None,
        "item sem carga também é limpo"
    );

    equip[2] = ItemResumo {
        index: 753,
        qty: 1,
        refine: 4,
        ..ItemResumo::VAZIO
    };
    equip[13] = ItemResumo {
        index: 591,
        qty: 1,
        refine: 4,
        ..ItemResumo::VAZIO
    };
    assert_eq!(
        mudanca_do_item_de_morte(&equip),
        None,
        "fora do Equip[13] ou outro item não muda"
    );
}

#[test]
fn save_de_penalidade_persiste_item_de_morte_mesmo_sem_perda_de_exp() {
    let mut personagem = PersonagemResumo {
        level: 35,
        exp: 4_250,
        ..PersonagemResumo::default()
    };
    personagem.equip[SLOT_ITEM_DE_MORTE] = ItemResumo {
        index: 1726,
        qty: 1,
        refine: 1,
        ..ItemResumo::VAZIO
    };
    let penalidade = PenalidadeDeMorte {
        exp_antes: 4_250,
        exp_depois: 4_250,
    };
    let save = save_de_penalidade(&personagem, &penalidade).expect("save só do item");
    let equip = save.equip.expect("mudança de Equip[13]");
    assert_eq!(equip.slot, 13);
    assert_eq!(
        equip.expected_item.map(|item| (item.index, item.refine)),
        Some((1726, 1))
    );
    assert_eq!(equip.after_item, None);
    assert_eq!((save.exp_expected, save.exp_after), (4_250, 4_250));
}

#[test]
fn nyerds_769_em_equip_13_decrementa_carga_e_limpa_ao_zerar() {
    let mut equip = [ItemResumo::VAZIO; 16];
    equip[SLOT_ITEM_DE_MORTE] = ItemResumo {
        index: ITEM_NYERDS,
        qty: 1,
        refine: 2,
        ..ItemResumo::VAZIO
    };
    let mudanca = mudanca_do_nyerds(&equip).expect("Nyerds 769");
    assert_eq!(mudanca.slot, 13);
    assert_eq!(
        mudanca.expected_item.map(|item| (item.index, item.refine)),
        Some((769, 2))
    );
    let depois = mudanca.after_item.expect("carga restante");
    assert_eq!((depois.index, depois.refine), (769, 1));
    aplicar_item_de_morte(&mut equip, &mudanca);
    assert_eq!((equip[13].index, equip[13].refine), (769, 1));

    equip[13].refine = 1;
    assert_eq!(
        mudanca_do_nyerds(&equip).and_then(|mudanca| mudanca.after_item),
        None,
        "última carga limpa o slot"
    );

    equip[13] = ItemResumo {
        index: 753,
        qty: 1,
        refine: 3,
        ..ItemResumo::VAZIO
    };
    assert_eq!(mudanca_do_nyerds(&equip), None, "753 não é Nyerds");
    assert!(
        mudanca_do_item_de_morte(&equip).is_some(),
        "753 segue o item de morte do respawn"
    );
}
