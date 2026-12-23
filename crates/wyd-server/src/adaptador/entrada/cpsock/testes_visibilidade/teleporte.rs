use std::io::Write;

use wyd_protocol::payload::{CNFCharacterLogin, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, ler_resposta};
use super::repo::servidor_com_cinco_clientes;
use super::{
    abrir, frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar,
};

#[test]
fn teleporte_ignora_sessoes_fora_da_vista_das_duas_janelas() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut d = abrir(&bind, "teste04");
    let mut e = abrir(&bind, "teste05");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    selecionar(&mut d);
    ler_create_mob(&mut d, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut d, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 14, (2133, 2100), b"Feiticeira");
    ler_pk_info(&mut b, 14, PKInfo::NORMAL);
    selecionar(&mut e);

    a.write_all(&frame_req_teleport(0, 91, 1))
        .expect("ReqTeleport ida");
    let (_, action_a) = ler_action(&mut a, 11);
    assert_eq!((action_a.pos_x, action_a.pos_y), (2116, 2100));
    assert_eq!((action_a.target_x, action_a.target_y), (1044, 1724));
    assert_eq!(action_a.effect, 1);
    ler_remove_mob(&mut a, 12, RemoveMob::OUT_OF_VIEW);
    ler_create_mob(&mut a, 15, (1044, 1724), b"Mago");
    ler_pk_info(&mut a, 15, PKInfo::NORMAL);

    let (_, action_b) = ler_action(&mut b, 11);
    assert_eq!((action_b.pos_x, action_b.pos_y), (2116, 2100));
    assert_eq!((action_b.target_x, action_b.target_y), (1044, 1724));
    ler_remove_mob(&mut b, 11, RemoveMob::OUT_OF_VIEW);

    ler_create_mob(&mut e, 11, (1044, 1724), b"Aprendiz");
    let (_, action_e) = ler_action(&mut e, 11);
    assert_eq!((action_e.pos_x, action_e.pos_y), (2116, 2100));
    assert_eq!((action_e.target_x, action_e.target_y), (1044, 1724));

    d.write_all(&frame_character_login(3, 1))
        .expect("sentinela de D");
    let (opcode, pacote) = ler_resposta(&mut d);
    assert_eq!(
        opcode,
        Opcode::CNFCharacterLogin.wire(),
        "D fora das duas janelas não recebe quadro do teleporte"
    );
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF de D");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2133, 2100));
    drop((a, b, d, e));
}
