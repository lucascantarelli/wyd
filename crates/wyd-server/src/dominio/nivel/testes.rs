use super::*;
use wyd_core::modelo::personagem::PersonagemResumo;

fn base_mortal() -> PersonagemResumo {
    let base_score = ScoreResumo {
        level: 1,
        ac: 4,
        damage: 5,
        strength: 8,
        intelligence: 4,
        dexterity: 7,
        constitution: 6,
        ..ScoreResumo::default()
    };
    PersonagemResumo {
        base_score,
        current_score: base_score,
        ..PersonagemResumo::default()
    }
}

#[test]
fn mortal_nivel_2_concede_5_de_score_2_de_especial_3_de_skill_e_1_de_ac() {
    let p = base_mortal();
    let plano = decidir_bonus_de_nivel(&p, 2).expect("Mortal nível 2");
    assert_eq!(plano.depois.level, 2);
    assert_eq!(plano.depois.score_bonus, 5);
    assert_eq!(plano.depois.special_bonus, 2);
    assert_eq!(plano.depois.skill_bonus, 3);
    assert_eq!(plano.depois.base_score.ac, 5);
    assert_eq!(plano.depois.current_score.ac, 5);
    assert_eq!(
        plano.bonus,
        BonusDeNivel {
            score_bonus_expected: 0,
            score_bonus_after: 5,
            special_bonus_expected: 0,
            special_bonus_after: 2,
            skill_bonus_expected: 0,
            skill_bonus_after: 3,
            base_ac_expected: 4,
            base_ac_after: 5,
            current_ac_expected: 4,
            current_ac_after: 5,
        }
    );
}

#[test]
fn mortal_nivel_1_para_6_soma_cinco_niveis() {
    let plano = decidir_bonus_de_nivel(&base_mortal(), 6).expect("Mortal nível 6");
    assert_eq!(plano.depois.score_bonus, 25);
    assert_eq!(plano.depois.special_bonus, 10);
    assert_eq!(plano.depois.skill_bonus, 15);
    assert_eq!(plano.depois.base_score.ac, 9);
    assert_eq!(plano.depois.current_score.ac, 9);
}

#[test]
fn fronteiras_de_skill_200_201_e_teto_da_formula_mortal() {
    let mut p = base_mortal();
    p.level = 199;
    p.base_score.level = 199;
    p.skill_bonus = 0;
    let plano = decidir_bonus_de_nivel(&p, 200).expect("199 para 200");
    assert_eq!(plano.depois.skill_bonus, 3);
    p.level = 200;
    p.base_score.level = 200;
    p.skill_bonus = 0;
    let plano = decidir_bonus_de_nivel(&p, 201).expect("200 para 201");
    assert_eq!(plano.depois.skill_bonus, 4);

    let plano = decidir_bonus_de_nivel(&base_mortal(), 400).expect("1 para 400");
    assert_eq!(plano.depois.score_bonus, 3360);
    assert_eq!(plano.depois.skill_bonus, 1397);
    assert_eq!(plano.depois.special_bonus, 798);
    assert_eq!(plano.depois.base_score.ac, 403);
    assert_eq!(plano.depois.current_score.ac, 403);
}

#[test]
fn pontos_gastos_reduzem_o_score_e_equipamento_nao_conta() {
    let mut p = base_mortal();
    p.base_score.strength = 12;
    p.current_score.strength = 108;
    let plano = decidir_bonus_de_nivel(&p, 2).expect("Mortal nível 2");
    assert_eq!(plano.depois.score_bonus, 1);
}

#[test]
fn tier_nao_mortal_sem_subida_e_classe_invalida_devolvem_none() {
    let p = base_mortal();
    assert_eq!(decidir_bonus_de_nivel(&p, 1), None);
    let mut arch = base_mortal();
    arch.tier = Tier::Arch;
    assert_eq!(decidir_bonus_de_nivel(&arch, 2), None);
    let mut outro = base_mortal();
    outro.tier = Tier::Outro;
    assert_eq!(decidir_bonus_de_nivel(&outro, 2), None);
    let mut invalido = base_mortal();
    invalido.class = 4;
    assert_eq!(decidir_bonus_de_nivel(&invalido, 2), None);
    assert_eq!(decidir_bonus_de_nivel(&base_mortal(), 401), None);
}
