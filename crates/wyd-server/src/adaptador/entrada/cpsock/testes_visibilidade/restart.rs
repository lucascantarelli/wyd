mod automatico;
mod chaos;
mod commit_incerto;
mod concorrencia;
mod corpo;
mod item_morte;
mod penalidade;
mod timeout;

use std::io::Write;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{
    CNFCharacterLogin, PKInfo, RemoveMob, SetHpMp, UpdateEtc, UpdateScore, WirePayload,
};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, frame_restart, ler_resposta};
use super::super::testes_movimento::aguardar_saida;
use super::combate::{atacar_one, ler_resposta_attack_one};
use super::repo::servidor_de_combate_com_observador_e_presenca;
use super::repo::{sem_quadro, servidor_com_dois_clientes};
use super::suporte::{abrir_com_cnf, personagem_de};
use super::{abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar};

#[test]
fn restart_avisa_observador_com_action_e_remove_mob_quando_sai_da_vista() {
    let (bind, _presenca) = servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    a.write_all(&frame_restart(91, 9)).expect("Restart de A");
    let (cabecalho_a, action_a) = ler_action(&mut a, 11);
    assert_eq!(cabecalho_a.key_word, 9);
    assert_eq!((action_a.pos_x, action_a.pos_y), (2116, 2100));
    assert_eq!((action_a.target_x, action_a.target_y), (2096, 2096));
    assert_eq!(action_a.effect, 1);
    assert_eq!(action_a.speed, 2);
    assert_eq!(action_a.route, [0u8; 24]);
    ler_remove_mob(&mut a, 12, RemoveMob::OUT_OF_VIEW);

    let (cabecalho_b, action_b) = ler_action(&mut b, 11);
    assert_eq!(
        cabecalho_b.client_tick, cabecalho_a.client_tick,
        "GridMulticast do restart"
    );
    assert_eq!((action_b.pos_x, action_b.pos_y), (2116, 2100));
    assert_eq!((action_b.target_x, action_b.target_y), (2096, 2096));
    assert_eq!(action_b.effect, 1);
    assert_eq!(action_b.speed, 2);
    assert_eq!(action_b.route, [0u8; 24]);
    ler_remove_mob(&mut b, 11, RemoveMob::OUT_OF_VIEW);

    a.write_all(&frame_character_login(3, 1))
        .expect("sentinela de A");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF de A");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2096, 2096));
    b.write_all(&frame_character_login(3, 1))
        .expect("sentinela de B");
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(
        opcode,
        Opcode::CNFCharacterLogin.wire(),
        "A fora da vista de B não gera quadro extra"
    );
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF de B");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2120, 2100));
    drop((a, b));
}

#[test]
fn morte_e_restart_renasce_no_spawn_com_hp_restaurado_e_pacotes_do_cliente() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2133, 2100), 31_100, 0);
    let (bind, hp, presenca) = servidor_de_combate_com_observador_e_presenca(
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

    atacar_one(&mut a, 12, 961);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0)],
        "ack do morto só sai depois do HP 0 persistido"
    );
    let resposta = ler_resposta_attack_one(&mut a, 961);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);
    ler_remove_mob(&mut c, 12, RemoveMob::DEATH);

    b.write_all(&frame_restart(91, 9)).expect("Restart de B");
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    assert_eq!(pacote.len(), UpdateScore::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho UpdateScore");
    assert_eq!(cabecalho.key_word, 9);
    assert_eq!(cabecalho.id, 12, "client_id do renascido");
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2), "HP restaurado");
    assert_eq!(score.max_hp, 31_100);
    assert_eq!(
        score.mp, score.curr_mp,
        "MP atual consistente no UpdateScore"
    );
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(pacote.len(), SetHpMp::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho SetHpMp");
    assert_eq!(cabecalho.key_word, 9);
    assert_eq!(cabecalho.id, 12, "client_id do renascido");
    let hpmp = SetHpMp::decode_checked(&pacote).expect("SetHpMp");
    assert_eq!(
        hpmp,
        SetHpMp {
            hp: 2,
            mp: score.curr_mp,
            req_hp: 2,
            req_mp: score.curr_mp,
        },
        "SetHpMp com HP 2, MP atual e pisos de ReqHp/ReqMp"
    );
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (cabecalho, action) = ler_action(&mut b, 12);
    assert_eq!(cabecalho.key_word, 9);
    assert_eq!((action.pos_x, action.pos_y), (2118, 2100));
    assert_eq!((action.target_x, action.target_y), (2096, 2096));
    assert_eq!(action.effect, 1);
    assert_eq!(action.speed, 2);
    assert_eq!(action.route, [0u8; 24]);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho UpdateEtc").id, 12);
    UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");

    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0), (12, 34, 2)]
    );
    assert_eq!(
        *presenca.teleportes.lock().expect("teleportes"),
        vec![(12, Ponto::novo(2096, 2096))]
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&12)
            .copied(),
        Some(Ponto::novo(2096, 2096)),
        "posição do renascido no mundo"
    );
    let (_relogin, cnf) = abrir_com_cnf(&bind, "teste02");
    assert_eq!(cnf.sel.score[3].hp, 2, "HP restaurado relido no login");
    sem_quadro(&mut a, "atacante fora da vista do spawn não recebe frames");
    sem_quadro(
        &mut c,
        "observador fora da vista do spawn não recebe frames",
    );
    drop((a, b, c));
}

#[test]
fn morto_que_desconecta_sem_restart_volta_com_hp_restaurado_no_proximo_login() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let observador = personagem_de("Guerreiro", 35, 9, (2133, 2100), 31_100, 0);
    let (bind, hp, presenca) = servidor_de_combate_com_observador_e_presenca(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 971);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let resposta = ler_resposta_attack_one(&mut a, 971);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);
    drop(b);
    aguardar_saida(&presenca, 12);

    let (mut b2, login) = abrir_com_cnf(&bind, "teste02");
    assert_eq!(
        login.sel.score[3].hp, 0,
        "o HP 0 do morto ficou persistido até o próximo login"
    );
    b2.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin de B");
    let (opcode, pacote) = ler_resposta(&mut b2);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF de B");
    assert_eq!(
        cnf.mob.current_score.hp, 2,
        "HP restaurado ao entrar em cena depois de morrer"
    );
    assert_eq!(ler_resposta(&mut b2).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut b2).0, Opcode::PKInfo.wire());
    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0), (12, 34, 2)]
    );
    drop((a, b2));
}
