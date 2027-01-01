use super::*;
use wyd_core::modelo::personagem::ScoreResumo;

fn base() -> PersonagemResumo {
    let mut p = PersonagemResumo::default();
    p.class = 0;
    p.level = 10;
    p.hp = 100;
    p.mp = 50;
    p.skill_bonus = 100;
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

fn dados(skill_index: i16, skill_point: i32) -> DadosDeSkillMaster {
    DadosDeSkillMaster {
        skill_index,
        skill_point,
        req_level: 0,
        req_str: 0,
        req_int: 0,
        req_dex: 0,
        req_con: 0,
    }
}

fn recusa_sem_mudar(
    p: &PersonagemResumo,
    detail: i16,
    dados: &DadosDeSkillMaster,
    erro: RecusaSkill,
) {
    let antes = p.clone();
    assert_eq!(aplicar_aprendizado(p, detail, Some(dados)), Err(erro));
    assert_eq!(p, &antes, "recusa não pode mutar o personagem");
}

#[test]
fn detail_fora_da_faixa_e_dado_ausente_ou_invalido_sao_fail_closed() {
    let p = base();
    for detail in [4999, 5096, 5102] {
        assert_eq!(
            pode_aprender(&p, detail, None),
            Err(RecusaSkill::DetalheForaDaFaixa),
            "detail {detail}"
        );
    }
    assert_eq!(pode_aprender(&p, 5000, None), Err(RecusaSkill::DadoAusente));
    let mut errado = dados(0, 24);
    errado.skill_index = 1;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&errado)),
        Err(RecusaSkill::DadoInvalido)
    );
    let mut negativo = dados(0, 24);
    negativo.skill_point = -1;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&negativo)),
        Err(RecusaSkill::DadoInvalido)
    );
    let mut req = dados(0, 24);
    req.req_int = -1;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&req)),
        Err(RecusaSkill::DadoInvalido)
    );
    let mut nivel = dados(0, 24);
    nivel.req_level = 401;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&nivel)),
        Err(RecusaSkill::DadoInvalido)
    );
    recusa_sem_mudar(&p, 5000, &errado, RecusaSkill::DadoInvalido);
}

#[test]
fn classe_errada_e_ja_aprendida_recusam_sem_mutar() {
    let mut p = base();
    p.class = 1;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&dados(0, 24))),
        Err(RecusaSkill::ClasseDiferente)
    );

    let mut p = base();
    p.learned_skill_mask = 1;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&dados(0, 24))),
        Err(RecusaSkill::JaAprendida)
    );
    recusa_sem_mudar(&p, 5000, &dados(0, 24), RecusaSkill::JaAprendida);
}

#[test]
fn pontos_de_skill_exatos_zeram_o_saldo_e_excesso_recusa() {
    let mut p = base();
    p.skill_bonus = 23;
    assert_eq!(
        pode_aprender(&p, 5000, Some(&dados(0, 24))),
        Err(RecusaSkill::PontoDeSkillInsuficiente)
    );
    recusa_sem_mudar(
        &p,
        5000,
        &dados(0, 24),
        RecusaSkill::PontoDeSkillInsuficiente,
    );

    p.skill_bonus = 24;
    let plano = aplicar_aprendizado(&p, 5000, Some(&dados(0, 24))).expect("saldo exato");
    assert_eq!(plano.depois.skill_bonus, 0);
    assert_eq!(plano.depois.learned_skill_mask, 1);
    assert_eq!(plano.depois.coin, 0, "slot comum não cobra ouro");
    assert_eq!(plano.alteracao.skill_index, 0);
    assert_eq!(plano.alteracao.mastery, MAESTRIA_APRENDIDA);
    assert_eq!(plano.alteracao.skill_bonus_expected, 24);
    assert_eq!(plano.alteracao.skill_bonus_after, 0);
    assert_eq!(plano.alteracao.learned_skill_mask_after, 1);
    assert_eq!(plano.alteracao.current_score, plano.depois.current_score);
}

#[test]
fn oitava_decima_sexta_e_vigesima_quarta_exigem_sete_bits_e_ouro() {
    let d7 = dados(7, 10);
    let mut p = base();
    assert_eq!(
        pode_aprender(&p, 5007, Some(&d7)),
        Err(RecusaSkill::SlotEspecialExigeAnteriores)
    );
    p.learned_skill_mask = 0x7F;
    p.coin = CUSTO_ESPECIAL - 1;
    assert_eq!(
        pode_aprender(&p, 5007, Some(&d7)),
        Err(RecusaSkill::OuroInsuficiente)
    );
    recusa_sem_mudar(&p, 5007, &d7, RecusaSkill::OuroInsuficiente);
    p.coin = CUSTO_ESPECIAL;
    let plano = aplicar_aprendizado(&p, 5007, Some(&d7)).expect("8ª skill");
    assert_eq!(plano.depois.learned_skill_mask, 0xFF);
    assert_eq!(plano.depois.coin, 0);
    assert_eq!(plano.depois.skill_bonus, 90);
    assert_eq!(plano.alteracao.coin_after, 0);

    p.learned_skill_mask = 0x7F | (1 << 15);
    assert_eq!(
        pode_aprender(&p, 5007, Some(&d7)),
        Err(RecusaSkill::SlotEspecialJaUsado)
    );

    let d15 = dados(15, 10);
    let mut p15 = base();
    p15.coin = CUSTO_ESPECIAL;
    assert_eq!(
        pode_aprender(&p15, 5015, Some(&d15)),
        Err(RecusaSkill::SlotEspecialExigeAnteriores)
    );
    p15.learned_skill_mask = 0x7F00 | (1 << 7);
    assert_eq!(
        pode_aprender(&p15, 5015, Some(&d15)),
        Err(RecusaSkill::SlotEspecialJaUsado)
    );
    p15.learned_skill_mask = 0x7F00;
    let plano = aplicar_aprendizado(&p15, 5015, Some(&d15)).expect("16ª skill");
    assert_eq!(plano.depois.learned_skill_mask, 0x7F00 | (1 << 15));
    assert_eq!(plano.depois.coin, 0);

    let d23 = dados(23, 10);
    let mut p23 = base();
    p23.learned_skill_mask = 0x7F_0000;
    p23.coin = CUSTO_ESPECIAL;
    let plano = aplicar_aprendizado(&p23, 5023, Some(&d23)).expect("24ª skill");
    assert_eq!(plano.depois.learned_skill_mask, 0x7F_0000 | (1 << 23));
    assert_eq!(plano.depois.coin, 0);
}

#[test]
fn pre_requisitos_de_nivel_e_especiais_recusam_sem_mutar() {
    let mut p = base();
    let mut d = dados(3, 84);
    d.req_level = 11;
    assert_eq!(
        pode_aprender(&p, 5003, Some(&d)),
        Err(RecusaSkill::NivelInsuficiente)
    );
    recusa_sem_mudar(&p, 5003, &d, RecusaSkill::NivelInsuficiente);
    d.req_level = 10;
    d.req_str = 999;
    d.req_int = 5;
    d.req_dex = 6;
    d.req_con = 7;
    assert_eq!(
        pode_aprender(&p, 5003, Some(&d)),
        Err(RecusaSkill::InteligenciaInsuficiente)
    );
    p.special[1] = 5;
    assert_eq!(
        pode_aprender(&p, 5003, Some(&d)),
        Err(RecusaSkill::DestrezaInsuficiente)
    );
    p.special[2] = 6;
    assert_eq!(
        pode_aprender(&p, 5003, Some(&d)),
        Err(RecusaSkill::ConstituicaoInsuficiente)
    );
    recusa_sem_mudar(&p, 5003, &d, RecusaSkill::ConstituicaoInsuficiente);
    p.special[3] = 7;
    let plano = aplicar_aprendizado(&p, 5003, Some(&d)).expect("pré-requisitos iguais passam");
    assert_eq!(plano.depois.learned_skill_mask, 1 << 3);
    assert_eq!(plano.depois.skill_bonus, 16);
    assert_eq!(plano.depois.coin, 0);
}

#[test]
fn soul_so_passa_no_mortal_e_gate_nao_altera_o_resumo() {
    let mut arch = base();
    arch.tier = Tier::Arch;
    arch.skill_bonus = 10_000;
    arch.coin = CUSTO_ESPECIAL;
    let antes = arch.clone();
    assert_eq!(
        gate_soul(&arch, SOUL_INDEX),
        Err(RecusaSkill::SoulSomenteMortal)
    );
    assert_eq!(
        RecusaSkill::SoulSomenteMortal.como_str(),
        "soul_somente_mortal"
    );
    let d = dados(102, 0);
    assert_eq!(
        aplicar_aprendizado(&arch, 5102, Some(&d)),
        Err(RecusaSkill::SoulSomenteMortal)
    );
    assert_eq!(
        aplicar_aprendizado(&arch, 5102, None),
        Err(RecusaSkill::SoulSomenteMortal),
        "gate SOUL vem antes da ausência de dado"
    );
    assert_eq!(arch, antes, "SOUL recusada não altera máscara nem saldo");
    assert_eq!(arch.learned_skill_mask & (1 << (102 % 24)), 0);

    let mut mortal = base();
    mortal.tier = Tier::Mortal;
    assert_eq!(gate_soul(&mortal, SOUL_INDEX), Ok(()));
    for indice in [97, 98, 99, 100, 101, 241] {
        assert_eq!(gate_soul(&arch, indice), Ok(()));
    }
    assert_eq!(
        aplicar_aprendizado(&mortal, 5102, None),
        Err(RecusaSkill::DetalheForaDaFaixa),
        "5102 não é aprendido pelo Skillmaster nem no Mortal"
    );
    assert_eq!(mortal.learned_skill_mask, 0);
}
