use std::io::Write;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{CNFCharacterLogin, PKInfo, RemoveMob, Restart, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, ler_resposta};
use super::repo::servidor_com_dois_clientes;
use super::{abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar};

fn frame_restart(tick: u32, key_word: u8) -> Vec<u8> {
    let mut frame = vec![0u8; Restart::WIRE_LEN];
    Restart.encode_into(&mut frame).expect("corpo Restart");
    Header {
        size: Restart::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::Restart.wire(),
        id: 329,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Restart");
    encode_in_place(&mut frame, key_word).expect("ofuscação Restart");
    frame
}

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
    assert_eq!((action_a.target_x, action_a.target_y), (2086, 2093));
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
    assert_eq!((action_b.target_x, action_b.target_y), (2086, 2093));
    assert_eq!(action_b.effect, 1);
    assert_eq!(action_b.speed, 2);
    assert_eq!(action_b.route, [0u8; 24]);
    ler_remove_mob(&mut b, 11, RemoveMob::OUT_OF_VIEW);

    a.write_all(&frame_character_login(3, 1))
        .expect("sentinela de A");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF de A");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2086, 2093));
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
