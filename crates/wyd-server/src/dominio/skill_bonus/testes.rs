use super::*;

fn personagem(tier: Tier, class: i16, level: i32) -> PersonagemResumo {
    PersonagemResumo {
        tier,
        class,
        level,
        ..PersonagemResumo::default()
    }
}

#[test]
fn formula_base_mortal_e_arch_confere_com_nivel_zero_based() {
    let mortal = personagem(Tier::Mortal, 0, 400);
    assert_eq!(derivar_skill_bonus(&mortal, 0, false), Some(1397));
    let arch = personagem(Tier::Arch, 0, 400);
    assert_eq!(derivar_skill_bonus(&arch, 0, false), Some(1509));
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Arch, 0, 1), 0, false),
        Some(112)
    );
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Mortal, 0, 1), 0, false),
        Some(0)
    );
}

#[test]
fn modulo_de_nivel_comeca_em_200_e_mantem_incremento_de_4() {
    let n200 = derivar_skill_bonus(&personagem(Tier::Mortal, 0, 200), 0, false);
    let n201 = derivar_skill_bonus(&personagem(Tier::Mortal, 0, 201), 0, false);
    assert_eq!(n200, Some(597));
    assert_eq!(n201, Some(601));
    assert_eq!(n201.unwrap() - n200.unwrap(), 4);
}

#[test]
fn custo_das_skills_aprendidas_reproduz_seed_das_sephira() {
    let mortal = personagem(Tier::Mortal, 0, 400);
    let arch = personagem(Tier::Arch, 0, 400);
    assert_eq!(derivar_skill_bonus(&mortal, 500, false), Some(897));
    assert_eq!(derivar_skill_bonus(&arch, 500, false), Some(1009));
}

#[test]
fn pilula_orc_soma_nove_e_custo_excessivo_zera() {
    let mortal = personagem(Tier::Mortal, 0, 400);
    assert_eq!(derivar_skill_bonus(&mortal, 500, true), Some(906));
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Mortal, 0, 10), 999, false),
        Some(0)
    );
}

#[test]
fn tier_classe_nivel_ou_custo_fora_do_escopo_nao_derivam() {
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Outro, 0, 400), 0, false),
        None
    );
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Mortal, 4, 400), 0, false),
        None
    );
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Mortal, 0, 0), 0, false),
        None
    );
    assert_eq!(
        derivar_skill_bonus(&personagem(Tier::Mortal, 0, 400), -1, false),
        None
    );
}
