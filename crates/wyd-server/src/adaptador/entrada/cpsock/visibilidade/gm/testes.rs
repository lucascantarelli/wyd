use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::personagem::PersonagemResumo;

use super::aplicar_no_resumo;
use crate::dominio::score;

fn personagem() -> PersonagemResumo {
    let mut p = PersonagemResumo {
        level: 400,
        hp: 1,
        mp: 1,
        ..PersonagemResumo::default()
    };
    p.base_score.level = 400;
    p.base_score.ac = 4;
    p.base_score.damage = 5;
    p
}

#[test]
fn ajuste_de_special_de_gm_sobrevive_ao_recalculo_do_score() {
    let mut p = personagem();
    aplicar_no_resumo(
        &mut p,
        &GmAjuste {
            special: Some([3, 4, 5, 6]),
            ..GmAjuste::default()
        },
    );
    assert_eq!(p.base_score.special, [3, 4, 5, 6]);
    assert_eq!(score::recalcular(&p).special, [3, 4, 5, 6]);
}
