//! Contrato de skills e quests (`WYDCORE-F3`).

use wyd_core::classes::Classe;
use wyd_core::quests::{EstadoQuest, Objetivo, Quest};
use wyd_core::skills::{aprender, Degrau, ErroSkill, Personagem, Skill};

fn base(id: u32, ordem: u8, linhagem: u8) -> Skill {
    Skill {
        id,
        classe: Classe::TransKnight,
        linhagem,
        degrau: Degrau::Base,
        ordem,
        custo: 2,
        nivel_minimo: 1,
        fama_minima: 0,
        prerequisito: None,
    }
}

#[test]
fn oitava_guarda_a_linhagem_da_nona() {
    let mut p = Personagem::novo(Classe::TransKnight);
    p.pontos = 20;
    for ordem in 1..=8 {
        aprender(&mut p, &base(u32::from(ordem), ordem, 1)).unwrap();
    }
    assert_eq!(p.linhagem_da_oitava, Some(1));
    let nona = Skill {
        id: 9,
        classe: Classe::TransKnight,
        linhagem: 1,
        degrau: Degrau::Nona,
        ordem: 0,
        custo: 255,
        nivel_minimo: 201,
        fama_minima: 0,
        prerequisito: Some(8),
    };
    p.nivel = 201;
    p.pontos = 255;
    aprender(&mut p, &nona).unwrap();
    assert!(p.aprendidas.contains(&9));
}

#[test]
fn todas_as_rejeicoes_sao_tipadas() {
    let mut p = Personagem::novo(Classe::TransKnight);
    let mut skill = base(1, 1, 0);
    skill.classe = Classe::Foema;
    assert_eq!(aprender(&mut p, &skill), Err(ErroSkill::ClasseErrada));

    skill.classe = Classe::TransKnight;
    skill.nivel_minimo = 10;
    assert_eq!(aprender(&mut p, &skill), Err(ErroSkill::NivelBaixo));
    skill.nivel_minimo = 1;
    skill.fama_minima = 1;
    assert_eq!(aprender(&mut p, &skill), Err(ErroSkill::FamaInsuficiente));
    skill.fama_minima = 0;
    p.pontos = 0;
    assert_eq!(
        aprender(&mut p, &skill),
        Err(ErroSkill::PontosInsuficientes)
    );
    p.pontos = 2;
    p.aprendidas = (1..=24).collect();
    skill.id = 99;
    assert_eq!(aprender(&mut p, &skill), Err(ErroSkill::Limite));
}

#[test]
fn quest_percorre_ciclo_e_satura() {
    let mut quest = Quest::nova(7, vec![Objetivo::novo(1, 2), Objetivo::novo(2, 1)]);
    assert_eq!(quest.estado, EstadoQuest::NaoIniciada);
    assert!(quest.aceitar());
    assert!(quest.progredir(1, 99));
    assert_eq!(quest.objetivos[0].atual, 2);
    assert_eq!(quest.estado, EstadoQuest::Ativa);
    assert!(quest.progredir(2, 1));
    assert_eq!(quest.estado, EstadoQuest::Concluida);
    assert!(!quest.progredir(2, 1));
}
