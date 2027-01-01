//! Loopback da morte e da vida no CPSock: `RemoveMob::DEATH` ao atacante e ao
//! observador, HP do alvo persistido e remoção do alvo morto da cena.

mod levelup;
mod premio_nivel;

use std::io::{Read, Write};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{CreateMob, PKInfo, RemoveMob, UpdateEtc, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::combate::{
    atacar_one, atacar_two, ler_resposta_attack_one, ler_resposta_attack_two, montar_cena,
    sondar_action,
};
use super::comercio_suporte::{catalogo, ler_send_item, mob_combatente};
use super::passo::frame_action;
use super::repo::{
    sem_quadro, servidor_com_dois_clientes_com_npcs_e_comercio, servidor_de_combate_com_observador,
};
use super::suporte::{
    abrir, ler_action, ler_create_mob, ler_motion, ler_pk_info, ler_remove_mob, ler_update_score,
    personagem_de, selecionar,
};

#[test]
fn alvo_repetido_sem_skill_em_dois_slots_leva_dois_golpes_no_mesmo_cooldown() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 10);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 1_000, 0);
    let (mut a, _b) = montar_cena(atacante, alvo, CatalogoDeHabilidades::default());

    atacar_two(&mut a, [12, 12], 951);
    let resposta = ler_resposta_attack_two(&mut a, 951);
    assert_eq!(resposta.dam[0].target_id, 12);
    assert_eq!(resposta.dam[1].target_id, 12);
    assert!(resposta.dam[0].damage > 0, "primeiro slot fere o alvo");
    assert!(
        resposta.dam[1].damage > 0,
        "segundo slot do mesmo alvo fere de novo (paridade com _MSG_Attack.cpp:297-331,1624)"
    );
    atacar_two(&mut a, [12, 12], 952);
    sondar_action(&mut a, 953);
}

fn atacante_de_abate() -> PersonagemResumo {
    let mut atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    atacante.level = 1;
    atacante.exp = 0;
    atacante.coin = 1_000;
    atacante.current_score.level = 1;
    atacante.base_score.level = 1;
    atacante.base_score.strength = 8;
    atacante.base_score.intelligence = 9;
    atacante.base_score.dexterity = 13;
    atacante.base_score.constitution = 6;
    atacante.current_score.ac = 0;
    atacante.current_score.dexterity = 0;
    atacante.critical = 0;
    atacante.learned_skill_mask = 0;
    atacante
}

#[test]
fn ataque_persiste_o_hp_do_alvo_atingido() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 10);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 100, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2133, 2100), 31_100, 0);
    let (bind, hp) = servidor_de_combate_com_observador(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 911);
    let resposta = ler_resposta_attack_one(&mut a, 911);
    let dano = resposta.dam[0].damage;
    assert!(dano > 0 && dano < 100, "dano não letal: {dano}");
    assert_eq!(*hp.lock().expect("hp gravado"), vec![(12, 34, 100 - dano)]);
    drop((a, b));
}

#[test]
fn morte_do_alvo_emite_remove_mob_death_ao_observador_na_vista() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2133, 2100), 31_100, 0);
    let (bind, _hp) = servidor_de_combate_com_observador(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    selecionar(&mut c);
    ler_create_mob(&mut c, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut c, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 13, (2133, 2100), b"Guerreiro");
    ler_pk_info(&mut b, 13, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 901);
    let resposta = ler_resposta_attack_one(&mut a, 901);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);
    ler_remove_mob(&mut c, 12, RemoveMob::DEATH);
    drop((a, b, c));
}

#[test]
fn morte_persiste_zero_remove_o_alvo_da_cena_e_recusa_novo_ataque() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2120, 2100), 31_100, 0);
    let (bind, hp) = servidor_de_combate_com_observador(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    selecionar(&mut c);
    let mut vistos = Vec::new();
    for _ in 0..2 {
        let (opcode, pacote) = ler_resposta(&mut c);
        assert_eq!(opcode, Opcode::CreateMob.wire());
        let mob = CreateMob::decode_checked(&pacote).expect("CreateMob de C");
        vistos.push((mob.mob_id, (mob.pos_x, mob.pos_y)));
        ler_pk_info(&mut c, mob.mob_id, PKInfo::NORMAL);
    }
    vistos.sort_unstable();
    assert_eq!(vistos, vec![(11, (2116, 2100)), (12, (2118, 2100))]);
    ler_create_mob(&mut a, 13, (2120, 2100), b"Guerreiro");
    ler_pk_info(&mut a, 13, PKInfo::NORMAL);
    ler_create_mob(&mut b, 13, (2120, 2100), b"Guerreiro");
    ler_pk_info(&mut b, 13, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    let resposta = ler_resposta_attack_one(&mut a, 921);
    assert_eq!(resposta.dam[0].damage, 10);
    assert_eq!(*hp.lock().expect("hp gravado"), vec![(12, 34, 0)]);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);
    ler_remove_mob(&mut c, 12, RemoveMob::DEATH);

    atacar_one(&mut c, 12, 922);
    c.write_all(&frame_action((2120, 2100), (2120, 2100), 2, 923))
        .expect("Action de sonda");
    let (cabecalho, _) = ler_action(&mut c, 30000);
    assert_eq!(cabecalho.client_tick, 923);
    drop((a, b, c));
}

#[test]
fn abate_de_mob_concede_recompensa_persiste_e_remove_o_mob_da_cena() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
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
    let _ = ler_update_score(&mut a, 11, 0);
    ler_motion(&mut a, 11, 14, 3);
    ler_create_mob(&mut a, 11, (2116, 2100), b"Aprendiz");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert!(etc.coin >= 1_000);
    let envio = ler_send_item(&mut a);
    assert_eq!(i16::from_le_bytes([envio.item[0], envio.item[1]]), 591);

    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1);
    assert_eq!((saves[0].exp_expected, saves[0].exp_after), (0, 4_250));
    assert_eq!((saves[0].level_expected, saves[0].level_after), (1, 6));
    assert_eq!(saves[0].coin_expected, 1_000);
    assert_eq!(saves[0].coin_after, i64::from(etc.coin));
    assert_eq!(saves[0].items.len(), 1);
    assert_eq!(saves[0].items[0].slot, 0);
    assert_eq!(saves[0].items[0].after_item.expect("drop").index, 591);

    selecionar(&mut b);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    atacar_one(&mut b, 1000, 932);
    sondar_action(&mut b, 933);
    sem_quadro(&mut b, "mob morto não é criado para quem entra depois");
    drop((a, b));
}

#[test]
fn alvo_mob_repetido_no_mesmo_pacote_concede_uma_so_recompensa() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    atacar_two(&mut a, [1000, 1000], 941);
    let resposta = ler_resposta_attack_two(&mut a, 941);
    assert!(resposta.dam[0].damage >= 10, "primeiro golpe letal");
    assert_eq!(
        resposta.dam[1].damage, 0,
        "slot repetido do mob já morto recebe zero"
    );
    ler_remove_mob(&mut a, 1000, RemoveMob::DEATH);
    let score = ler_update_score(&mut a, 11, 0);
    assert_eq!(
        score.level, 5,
        "um único level-up gera um único UpdateScore"
    );
    ler_motion(&mut a, 11, 14, 3);
    ler_create_mob(&mut a, 11, (2116, 2100), b"Aprendiz");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(
        UpdateEtc::decode_checked(&pacote).expect("UpdateEtc").exp,
        4_250
    );
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));
    assert_eq!(i16::from_le_bytes([envio.item[0], envio.item[1]]), 591);
    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1, "um único abate gera uma recompensa");
    assert_eq!(saves[0].items.len(), 1);
    drop(a);
}

#[test]
fn recompensa_incerta_fecha_a_conexao_sem_resposta_de_ataque() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    comercio.falhar_uma_vez(StoreError::CommitUncertain);
    atacar_one(&mut a, 1000, 942);
    let mut byte = [0u8; 1];
    let lidos = a.read(&mut byte).expect("EOF do servidor");
    assert_eq!(lidos, 0, "servidor fecha sem responder ataque incerto");
}
