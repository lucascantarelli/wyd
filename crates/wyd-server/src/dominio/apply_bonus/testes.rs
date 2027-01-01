use super::*;
use wyd_core::modelo::personagem::ScoreResumo;

fn base() -> PersonagemResumo {
    let mut p = PersonagemResumo::default();
    p.class = 0;
    p.level = 10;
    p.hp = 100;
    p.mp = 50;
    p.base_score = ScoreResumo {
        level: 10,
        ac: 10,
        damage: 10,
        hp: 110,
        mp: 55,
        max_hp: 110,
        max_mp: 55,
        strength: 6,
        intelligence: 4,
        dexterity: 5,
        constitution: 6,
        ..ScoreResumo::default()
    };
    p.current_score = score::recalcular(&p);
    p.hp_max = p.current_score.max_hp;
    p.mp_max = p.current_score.max_mp;
    p
}

fn aplicar(dec: DecisaoDeBonus) -> PlanoDeBonus {
    match dec {
        DecisaoDeBonus::Aplicar(plano) => *plano,
        outro => panic!("esperava Aplicar, veio {outro:?}"),
    }
}

#[test]
fn tipo0_pontos_de_1_e_de_100_escolhem_por_saldo() {
    let mut p = base();
    p.score_bonus = 299;
    let plano = aplicar(decidir(&p, 0, 0));
    assert_eq!(plano.depois.score_bonus, 298);
    assert_eq!(plano.depois.base_score.strength, 7);
    assert_eq!(plano.alteracao.atributos, Some([7, 4, 5, 6]));
    assert_eq!(plano.alteracao.especial, None);
    assert_eq!(plano.alteracao.score_bonus_expected, 299);
    assert_eq!(plano.alteracao.score_bonus_after, 298);

    let mut cheio = base();
    cheio.score_bonus = 300;
    let plano = aplicar(decidir(&cheio, 0, 0));
    assert_eq!(plano.depois.score_bonus, 200);
    assert_eq!(plano.depois.base_score.strength, 106);
    assert_eq!(plano.alteracao.atributos, Some([106, 4, 5, 6]));
}

#[test]
fn tipo0_int_e_con_somam_max_ao_base_e_ao_corrente() {
    let p = base();
    let mut com_int = p.clone();
    com_int.score_bonus = 1;
    let plano = aplicar(decidir(&com_int, 0, 1));
    assert_eq!(plano.depois.base_score.intelligence, 5);
    assert_eq!(plano.depois.base_score.max_mp, 57, "BaseScore.MaxMp +2");
    assert_eq!(plano.depois.current_score.max_mp, 114, "dobra com Int +1");
    assert_eq!(plano.depois.base_score.max_hp, 110);
    assert_eq!(plano.alteracao.vida_max, Some([220, 114]));

    let mut com_con = p.clone();
    com_con.score_bonus = 300;
    let plano = aplicar(decidir(&com_con, 0, 3));
    assert_eq!(plano.depois.base_score.constitution, 106);
    assert_eq!(plano.depois.base_score.max_hp, 310, "BaseScore.MaxHp +200");
    assert_eq!(plano.depois.current_score.max_hp, 620, "dobra com Con +100");
    assert_eq!(plano.alteracao.vida_max, Some([620, 110]));

    for detail in [0, 2] {
        let mut p = base();
        p.score_bonus = 1;
        let plano = aplicar(decidir(&p, 0, detail));
        assert_eq!(plano.depois.base_score.max_hp, 110);
        assert_eq!(plano.depois.base_score.max_mp, 55);
        assert_eq!(plano.depois.current_score.max_hp, 220);
        assert_eq!(plano.depois.current_score.max_mp, 110);
        assert_eq!(plano.alteracao.vida_max, None);
    }
}

#[test]
fn tipo0_sem_pontos_detalhe_invalido_morto_e_limite() {
    let mut p = base();
    p.score_bonus = 0;
    assert_eq!(decidir(&p, 0, 0), DecisaoDeBonus::SomenteScore);
    p.score_bonus = 1;
    assert_eq!(
        decidir(&p, 0, 4),
        DecisaoDeBonus::Ignorar("atributo_fora_da_faixa")
    );
    assert_eq!(
        decidir(&p, 0, -1),
        DecisaoDeBonus::Ignorar("atributo_fora_da_faixa")
    );
    p.hp = 0;
    assert_eq!(decidir(&p, 0, 0), DecisaoDeBonus::Recusar("morto"));
    let mut cheio = base();
    cheio.score_bonus = 300;
    cheio.base_score.strength = i16::MAX - 1;
    assert_eq!(
        decidir(&cheio, 0, 0),
        DecisaoDeBonus::Recusar("atributo_no_limite")
    );
}

#[test]
fn tipo1_respeita_metade_do_nivel_em_level_db() {
    let mut p = base();
    p.special_bonus = 1;
    p.special[0] = 14;
    p.base_score.special[0] = 14;
    let plano = aplicar(decidir(&p, 1, 0));
    assert_eq!(plano.depois.special_bonus, 0);
    assert_eq!(plano.depois.special[0], 15);
    assert_eq!(plano.depois.base_score.special[0], 15);
    assert_eq!(plano.alteracao.especial, Some([15, 0, 0, 0]));

    p.special[0] = 15;
    assert_eq!(
        decidir(&p, 1, 0),
        DecisaoDeBonus::Recusar("especial_no_limite")
    );
    p.special[0] = 0;

    let mut nivel1 = base();
    nivel1.level = 1;
    nivel1.special_bonus = 1;
    let plano = aplicar(decidir(&nivel1, 1, 1));
    assert_eq!(plano.depois.special[1], 1);
    nivel1.special[1] = 1;
    assert_eq!(
        decidir(&nivel1, 1, 1),
        DecisaoDeBonus::Recusar("especial_no_limite")
    );
}

#[test]
fn tipo1_sem_pontos_detalhe_invalido_e_caps_200_255() {
    let mut p = base();
    assert_eq!(decidir(&p, 1, 0), DecisaoDeBonus::SomenteEtc);
    p.special_bonus = 1;
    assert_eq!(
        decidir(&p, 1, 4),
        DecisaoDeBonus::Ignorar("especial_fora_da_faixa")
    );

    let mut p = base();
    p.level = 400;
    p.special_bonus = 1;
    p.special[0] = 200;
    assert_eq!(
        decidir(&p, 1, 0),
        DecisaoDeBonus::Recusar("especial_no_limite")
    );

    p.special[1] = 200;
    p.learned_skill_mask = 1 << 7;
    let plano = aplicar(decidir(&p, 1, 1));
    assert_eq!(plano.depois.special[1], 201);
    p.special[1] = 254;
    assert_eq!(aplicar(decidir(&p, 1, 1)).depois.special[1], 255);
    p.special[1] = 255;
    assert_eq!(
        decidir(&p, 1, 1),
        DecisaoDeBonus::Recusar("especial_no_limite")
    );

    p.special[2] = 200;
    assert_eq!(
        decidir(&p, 1, 2),
        DecisaoDeBonus::Recusar("especial_no_limite")
    );
    p.learned_skill_mask = 1 << 15;
    assert_eq!(aplicar(decidir(&p, 1, 2)).depois.special[2], 201);

    p.learned_skill_mask = 0;
    p.special[0] = 0;
    p.special[3] = 0;
    let mut max255 = base();
    max255.level = 400;
    max255.special_bonus = 1;
    max255.special[3] = 254;
    max255.learned_skill_mask = 1 << 23;
    assert_eq!(aplicar(decidir(&max255, 1, 3)).depois.special[3], 255);
}

#[test]
fn tipo2_e_tipo_desconhecido_ficam_fora_da_fase_3() {
    let mut p = base();
    p.score_bonus = 1;
    p.special_bonus = 1;
    assert_eq!(
        decidir(&p, 2, 5000),
        DecisaoDeBonus::Ignorar("tipo_fora_do_escopo")
    );
    assert_eq!(
        decidir(&p, 9, 0),
        DecisaoDeBonus::Ignorar("tipo_desconhecido")
    );
    assert_eq!(p.score_bonus, 1);
    assert_eq!(p.special_bonus, 1);
}
