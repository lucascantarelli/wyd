//! Loopback do chaos da morte PvP: transferência de CP do assassino,
//! recuperação da vítima, streaks e persistência junto da morte.

use std::io::Write;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::{PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::{frame_restart, ler_resposta};
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::repo::servidor_de_combate_com_comercio;
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

fn campo() -> (PersonagemResumo, PersonagemResumo, PersonagemResumo) {
    let mut atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    atacante.cp = 0;
    atacante.cur_kill = 0;
    atacante.tot_kill = 0;
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55; // PKPoint 20
    alvo.cur_kill = 3;
    alvo.tot_kill = 9;
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    let observador = personagem_de("Guerreiro", 35, 9, (2317, 2300), 31_100, 0);
    (atacante, alvo, observador)
}

#[test]
fn morte_pvp_no_campo_persiste_cp_e_streaks_junto_da_morte() {
    let (atacante, alvo, observador) = campo();
    let (bind, comercio) = servidor_de_combate_com_comercio(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2302, 2300), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let resposta = ler_resposta_attack_one(&mut a, 921);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);

    // Antes do Restart, a vítima já teve CP/CurKill gravados junto da morte.
    let vitima = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(vitima.cp, -54, "recupera 1 de CP no campo");
    assert_eq!(vitima.cur_kill, 0, "CurKill da vítima zera");
    assert_eq!(vitima.tot_kill, 9, "TotKill da vítima não muda");
    let assassino = comercio
        .personagem_persistido(33)
        .expect("assassino persistido");
    assert_eq!(assassino.cp, -2, "3*20/-25 = -2 de CP");
    assert_eq!((assassino.cur_kill, assassino.tot_kill), (1, 1));

    let chaos: Vec<_> = comercio
        .recompensas()
        .into_iter()
        .filter_map(|save| save.chaos)
        .collect();
    assert_eq!(chaos.len(), 2, "assassino e vítima gravam chaos");
    assert!(chaos.iter().any(|c| {
        (c.cp_expected, c.cp_after) == (0, -2)
            && (c.cur_kill_expected, c.cur_kill_after) == (0, 1)
            && (c.tot_kill_expected, c.tot_kill_after) == (0, 1)
    }));
    assert!(chaos.iter().any(|c| {
        (c.cp_expected, c.cp_after) == (-55, -54)
            && (c.cur_kill_expected, c.cur_kill_after) == (3, 0)
            && c.tot_kill_after == 9
    }));

    b.write_all(&frame_restart(91, 9)).expect("Restart de B");
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = wyd_protocol::payload::UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, _) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = wyd_protocol::payload::UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(
        etc.exp, 199_603,
        "penalidade usa o CP anterior à recuperação (PKPoint 20)"
    );
    let vitima = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(vitima.cp, -54, "CP recuperado permanece após o respawn");
    assert_eq!(vitima.cur_kill, 0);
    drop((a, b));
}
