use std::io::Write;
use std::net::TcpStream;

use wyd_protocol::payload::{Action, CNFCharacterLogin, CreateMob, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, ler_resposta};
use super::passo::{frame_action, ROTA};
use super::repo::servidor_com_cinco_clientes;
use super::{
    abrir, frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar,
};

fn conferir_action(action: &Action, alvo: (i16, i16)) {
    assert_eq!((action.pos_x, action.pos_y), alvo);
    assert_eq!((action.target_x, action.target_y), alvo);
    assert_eq!(action.effect, 0);
    assert_eq!(action.speed, 2);
    assert_eq!(action.route, ROTA);
}

fn confirmar_posicao_repetida(stream: &mut TcpStream, pos: (i16, i16)) {
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin repetido");
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do repetido");
    assert_eq!(
        (cnf.pos_x, cnf.pos_y),
        pos,
        "posição da cena preservada no movimento sem delta"
    );
}

fn cena_com_movimento_sem_delta() -> (TcpStream, TcpStream) {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut d = abrir(&bind, "teste04");
    selecionar(&mut a);
    a.write_all(&frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action de A");
    let (_, action_a) = ler_action(&mut a, 30000);
    conferir_action(&action_a, (2118, 2100));
    confirmar_posicao_repetida(&mut a, (2118, 2100));
    selecionar(&mut d);
    ler_create_mob(&mut d, 11, (2118, 2100), b"Aprendiz");
    ler_pk_info(&mut d, 11, PKInfo::NORMAL);
    ler_create_mob(&mut a, 14, (2133, 2100), b"Feiticeira");
    ler_pk_info(&mut a, 14, PKInfo::NORMAL);
    (a, d)
}

#[test]
fn passo_valido_atende_quatro_deltas_e_ignora_quem_esta_fora_das_janelas() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    let mut d = abrir(&bind, "teste04");
    let mut e = abrir(&bind, "teste05");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    selecionar(&mut c);
    ler_create_mob(&mut a, 13, (2101, 2100), b"Guerreiro");
    ler_pk_info(&mut a, 13, PKInfo::NORMAL);
    ler_create_mob(&mut c, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut c, 11, PKInfo::NORMAL);
    selecionar(&mut d);
    ler_create_mob(&mut b, 14, (2133, 2100), b"Feiticeira");
    ler_pk_info(&mut b, 14, PKInfo::NORMAL);
    ler_create_mob(&mut d, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut d, 12, PKInfo::NORMAL);
    selecionar(&mut e);

    a.write_all(&frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action");
    let (_, action_a) = ler_action(&mut a, 30000);
    conferir_action(&action_a, (2118, 2100));
    ler_remove_mob(&mut a, 13, RemoveMob::OUT_OF_VIEW);
    ler_create_mob(&mut a, 14, (2133, 2100), b"Feiticeira");
    ler_pk_info(&mut a, 14, PKInfo::NORMAL);

    let (_, action_b) = ler_action(&mut b, 11);
    conferir_action(&action_b, (2118, 2100));

    let (_, action_c) = ler_action(&mut c, 11);
    conferir_action(&action_c, (2118, 2100));
    ler_remove_mob(&mut c, 11, RemoveMob::OUT_OF_VIEW);

    ler_create_mob(&mut d, 11, (2118, 2100), b"Aprendiz");
    let (_, action_d) = ler_action(&mut d, 11);
    conferir_action(&action_d, (2118, 2100));

    b.write_all(&frame_action((2120, 2100), (2120, 2102), 2, 78))
        .expect("Action do observador na ação pura");
    let (cabecalho_b, _) = ler_action(&mut b, 30000);
    assert_eq!(
        cabecalho_b.client_tick, 78,
        "Acao pura não deixa quadro extra"
    );

    c.write_all(&frame_action((2101, 2100), (2101, 2102), 2, 79))
        .expect("Action do observador que saiu");
    let (cabecalho_c, _) = ler_action(&mut c, 30000);
    assert_eq!(
        cabecalho_c.client_tick, 79,
        "quem saiu não recebe quadro extra"
    );

    e.write_all(&frame_action((1044, 1724), (1044, 1726), 2, 80))
        .expect("Action do observador fora das janelas");
    let (cabecalho_e, _) = ler_action(&mut e, 30000);
    assert_eq!(
        cabecalho_e.client_tick, 80,
        "fora das duas janelas não recebe nada"
    );
    drop((a, b, c, d, e));
}

#[test]
fn selecao_registra_cena_somente_depois_dos_quadros_proprios() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);

    b.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin de B");
    let (opcode_cnf, pacote_cnf) = ler_resposta(&mut b);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote_cnf).expect("CNF de B");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2120, 2100));
    assert_eq!(cnf.slot, 3);

    let (opcode_mob, pacote_mob) = ler_resposta(&mut b);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    let mob = CreateMob::decode_checked(&pacote_mob).expect("CreateMob próprio de B");
    assert_eq!(mob.mob_id, cnf.client_id);
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    let (opcode_pk, pacote_pk) = ler_resposta(&mut b);
    assert_eq!(opcode_pk, Opcode::PKInfo.wire());
    assert_eq!(
        Header::decode(&pacote_pk).expect("cabeçalho PKInfo").id,
        cnf.client_id
    );
    assert_eq!(
        PKInfo::decode_checked(&pacote_pk).expect("PKInfo").parm,
        PKInfo::NORMAL
    );

    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    drop((a, b));
}

#[test]
fn character_login_repetido_nao_reanuncia_create_mob_nem_reseta_posicao() {
    let (bind, presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    a.write_all(&frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action de A");
    let (_, action_a) = ler_action(&mut a, 30000);
    conferir_action(&action_a, (2118, 2100));
    let (_, action_b) = ler_action(&mut b, 11);
    conferir_action(&action_b, (2118, 2100));

    a.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin repetido");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do repetido");
    assert_eq!(
        (cnf.pos_x, cnf.pos_y),
        (2118, 2100),
        "CNF próprio não volta à posição inicial"
    );
    a.write_all(&frame_character_login(0, 1))
        .expect("CharacterLogin repetido com outro slot");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf_outro = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do outro slot");
    assert_eq!(cnf_outro.slot, 3, "slot em cena preservado");
    assert_eq!(&cnf_outro.mob.mob_name[..8], b"Aprendiz");
    assert_eq!(
        (cnf_outro.pos_x, cnf_outro.pos_y),
        (2118, 2100),
        "posição da cena preservada com outro slot"
    );
    assert_eq!(
        presenca.entradas.lock().expect("entradas").len(),
        2,
        "CharacterLogin repetido não reentra no mundo"
    );

    b.write_all(&frame_action((2120, 2100), (2120, 2102), 2, 78))
        .expect("Action de B");
    let (cabecalho_b, _) = ler_action(&mut b, 30000);
    assert_eq!(
        cabecalho_b.client_tick, 78,
        "B não recebe CreateMob duplicado do repetido"
    );
    let (_, action_b_para_a) = ler_action(&mut a, 12);
    conferir_action(&action_b_para_a, (2120, 2102));

    selecionar(&mut c);
    c.write_all(&frame_action((2101, 2100), (2101, 2102), 2, 79))
        .expect("Action de C");
    let (cabecalho_c, _) = ler_action(&mut c, 30000);
    assert_eq!(cabecalho_c.client_tick, 79, "C não vê A na posição inicial");
    drop((a, b, c));
}

#[test]
fn movimento_sem_delta_mantem_posicao_para_logout() {
    let (a, mut d) = cena_com_movimento_sem_delta();
    drop(a);
    ler_remove_mob(&mut d, 11, RemoveMob::LOGOUT);
    drop(d);
}

#[test]
fn movimento_sem_delta_mantem_posicao_para_teleporte() {
    let (mut a, mut d) = cena_com_movimento_sem_delta();
    a.write_all(&frame_req_teleport(0, 79, 1))
        .expect("ReqTeleport");
    let (_, action_teleporte_a) = ler_action(&mut a, 11);
    assert_eq!(
        (action_teleporte_a.pos_x, action_teleporte_a.pos_y),
        (2118, 2100)
    );
    assert_eq!(
        (action_teleporte_a.target_x, action_teleporte_a.target_y),
        (1044, 1724)
    );
    assert_eq!(action_teleporte_a.effect, 1);
    ler_remove_mob(&mut a, 14, RemoveMob::OUT_OF_VIEW);

    let (_, action_b) = ler_action(&mut d, 11);
    assert_eq!((action_b.pos_x, action_b.pos_y), (2118, 2100));
    assert_eq!((action_b.target_x, action_b.target_y), (1044, 1724));
    assert_eq!(action_b.effect, 1);
    ler_remove_mob(&mut d, 11, RemoveMob::OUT_OF_VIEW);
    drop((a, d));
}
