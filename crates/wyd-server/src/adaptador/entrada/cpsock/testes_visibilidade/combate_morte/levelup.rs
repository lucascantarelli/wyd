//! Loopback do level-up da recompensa: `UpdateScore`, `Motion(14,3)`,
//! `CreateMob` normal do próprio personagem e `UpdateEtc`; o abate que não sobe
//! de nível continua mandando só `UpdateEtc` e `SendItem`.

use std::net::TcpStream;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_protocol::payload::{CreateMob, PKInfo, RemoveMob, UpdateEtc, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::ler_resposta;
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::comercio_suporte::{catalogo, ler_send_item, mob_combatente};
use super::super::repo::{
    sem_quadro, servidor_com_dois_clientes_com_npcs_e_comercio,
    servidor_de_combate_com_mobs_e_observadores,
};
use super::super::suporte::{
    abrir, ler_create_mob, ler_motion, ler_pk_info, ler_remove_mob, ler_update_score,
    personagem_de, selecionar,
};
use super::atacante_de_abate;

fn ler_create_mob_do_level_up(stream: &mut TcpStream) -> CreateMob {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho CreateMob");
    assert_eq!(cabecalho.id, 30000);
    CreateMob::decode_checked(&pacote).expect("CreateMob do level-up")
}

#[test]
fn level_up_envia_motion_14_3_entre_update_score_e_update_etc() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    atacar_one(&mut a, 1000, 931);
    let resposta = ler_resposta_attack_one(&mut a, 931);
    assert_eq!(resposta.current_exp, 4_250);
    ler_remove_mob(&mut a, 1000, RemoveMob::DEATH);
    let score = ler_update_score(&mut a, 11, 0);
    assert_eq!(score.level, 5, "nível 6 do banco sai 0-based no fio");
    assert_eq!(score.ac, 5, "AC corrente soma os 5 níveis ganhos");
    let motion = ler_motion(&mut a, 11, 14, 3);
    assert_eq!((motion.motion, motion.parm, motion.not_used), (14, 3, 0));
    let mob = ler_create_mob_do_level_up(&mut a);
    assert_eq!(mob.mob_id, 11);
    assert_eq!((mob.pos_x, mob.pos_y), (2116, 2100));
    assert_eq!(mob.name_bytes(), b"Aprendiz");
    assert_eq!(mob.level, 5, "nível 6 do banco sai 0-based no fio");
    assert_eq!(mob.create_type, CreateMob::CREATE_NORMAL);
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(
        opcode,
        Opcode::UpdateEtc.wire(),
        "UpdateEtc vem depois do Motion(14,3) e do CreateMob"
    );
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(etc.exp, 4_250);
    assert_eq!(
        (etc.score_bonus, etc.special_bonus, etc.skill_bonus),
        (25, 10, 15),
        "bônus Mortal dos 5 níveis (fórmula 6 * 5 - 5)"
    );
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));

    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1);
    assert_eq!((saves[0].level_expected, saves[0].level_after), (1, 6));
    assert_eq!(saves[0].exp_after, 4_250);
    let bonus = saves[0].bonus_de_nivel.expect("bônus de nível Mortal");
    assert_eq!(
        (
            bonus.score_bonus_after,
            bonus.special_bonus_after,
            bonus.skill_bonus_after
        ),
        (25, 10, 15)
    );
    assert_eq!(
        (bonus.base_ac_after, bonus.current_ac_after),
        (5, 5),
        "AC base e corrente sobem 5 níveis"
    );
    drop(a);
}

#[test]
fn level_up_multicast_create_mob_aos_observadores_na_vista() {
    let observador = personagem_de("Caçadora", 34, 8, (2120, 2100), 31_100, 0);
    let distante = personagem_de("Guerreiro", 35, 9, (2300, 2300), 31_100, 0);
    let (bind, _comercio) = servidor_de_combate_com_mobs_e_observadores(
        vec![mob_combatente()],
        catalogo(),
        CatalogoDeHabilidades::default(),
        [atacante_de_abate(), observador, distante],
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    let mut b = abrir(&bind, "teste02");
    selecionar(&mut b);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    ler_create_mob(&mut b, 1000, (2117, 2100), b"Gremlin");
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);

    let mut c = abrir(&bind, "teste03");
    selecionar(&mut c);
    sem_quadro(&mut c, "observador fora da vista não vê A, B nem o NPC");

    atacar_one(&mut a, 1000, 931);
    let resposta = ler_resposta_attack_one(&mut a, 931);
    assert_eq!(resposta.current_exp, 4_250);
    ler_remove_mob(&mut a, 1000, RemoveMob::DEATH);
    let score = ler_update_score(&mut a, 11, 0);
    assert_eq!(score.level, 5);
    ler_motion(&mut a, 11, 14, 3);
    let proprio = ler_create_mob_do_level_up(&mut a);
    assert_eq!(proprio.mob_id, 11);
    assert_eq!(proprio.create_type, CreateMob::CREATE_NORMAL);
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));

    ler_remove_mob(&mut b, 1000, RemoveMob::DEATH);
    let observado = ler_create_mob_do_level_up(&mut b);
    assert_eq!(observado.mob_id, 11);
    assert_eq!((observado.pos_x, observado.pos_y), (2116, 2100));
    assert_eq!(observado.name_bytes(), b"Aprendiz");
    assert_eq!(observado.level, 5, "novo nível 0-based no fio");
    assert_eq!(observado.create_type, CreateMob::CREATE_NORMAL);
    sem_quadro(
        &mut b,
        "observador na vista recebe um único CreateMob do level-up",
    );
    sem_quadro(
        &mut c,
        "observador fora da vista não recebe CreateMob do level-up",
    );
    drop((a, b, c));
}

#[test]
fn abate_sem_level_up_nao_envia_update_score() {
    let mut atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    atacante.level = 250;
    atacante.exp = 164_046_770;
    atacante.coin = 1_000;
    atacante.current_score.level = 250;
    atacante.base_score.level = 250;
    atacante.current_score.ac = 0;
    atacante.current_score.dexterity = 0;
    atacante.critical = 0;
    atacante.learned_skill_mask = 0;
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante,
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    atacar_one(&mut a, 1000, 931);
    let resposta = ler_resposta_attack_one(&mut a, 931);
    assert!(
        resposta.dam[0].damage >= 10,
        "dano letal: {}",
        resposta.dam[0].damage
    );
    ler_remove_mob(&mut a, 1000, RemoveMob::DEATH);
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(
        opcode,
        Opcode::UpdateEtc.wire(),
        "sem level-up não há UpdateScore, Motion nem CreateMob entre RemoveMob e UpdateEtc"
    );
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(etc.exp, resposta.current_exp);
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));

    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].level_expected, 250);
    assert_eq!(saves[0].level_after, 250);
    assert_eq!(saves[0].exp_after, resposta.current_exp);
    drop(a);
}
