//! Loopback da penalidade de morte no respawn: EXP da referência, CP do banco e ausência de
//! drop de item (`PKDrop` desligado).

use std::io::Write;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::{PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::{frame_restart, ler_resposta};
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::repo::servidor_de_combate_com_comercio;
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

#[test]
fn restart_aplica_penalidade_de_exp_da_referencia_sem_dropar_item_e_volta_com_hp_dois() {
    // Fora da cidade: a morte PvP no campo usa `pvpExpLoss` (referência OpenWYD).
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2317, 2300), 31_100, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55; // PKPoint 20: faixa de chaos (10, 25] => ×3 na referência
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    let item = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    alvo.carry[0] = item;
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

    b.write_all(&frame_restart(91, 9)).expect("Restart de B");
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = wyd_protocol::payload::UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(
        wyd_protocol::payload::SetHpMp::decode_checked(&pacote)
            .expect("SetHpMp")
            .hp,
        2
    );
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = wyd_protocol::payload::UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(
        etc.exp, 199_603,
        "nível 35 do legado (36 no banco), PKPoint 20: 17472/22*3/6 = 397"
    );

    let saves = comercio.recompensas();
    let penalidade = saves
        .iter()
        .find(|save| save.exp_expected == 200_000 && save.exp_after == 199_603)
        .expect("save da penalidade de EXP");
    assert_eq!(
        (penalidade.level_expected, penalidade.level_after),
        (36, 36)
    );
    assert!(
        penalidade.items.is_empty(),
        "PKDrop desligado na referência: a mochila não muda"
    );
    assert!(penalidade.chaos.is_none(), "chaos já foi gravado na morte");
    let vitima = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(vitima.cp, -54, "vítima recupera 1 de CP no campo");
    assert_eq!(vitima.cur_kill, 0, "CurKill da vítima zera");
    let assassino = comercio
        .personagem_persistido(33)
        .expect("assassino persistido");
    assert_eq!(assassino.cp, -2, "3*20/-25 = -2 de CP no campo");
    assert_eq!((assassino.cur_kill, assassino.tot_kill), (1, 1));
    let (_b2, cnf) = super::super::suporte::abrir_com_cnf(&bind, "teste02");
    assert_eq!(cnf.sel.exp[3], 199_603);
    assert_eq!(cnf.sel.score[3].hp, 2);
    assert_eq!(
        comercio
            .personagem_persistido(34)
            .expect("personagem persistido")
            .carry[0]
            .index,
        591,
        "item da mochila continua persistido"
    );
    drop((a, b));
}
