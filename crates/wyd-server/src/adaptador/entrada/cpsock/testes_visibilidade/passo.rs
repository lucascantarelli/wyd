use std::io::Write;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::repo::servidor_com_dois_clientes;
use super::{abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar};
use crate::adaptador::entrada::cpsock::teleporte::agora_ms;

pub(super) const ROTA: [u8; 24] = [7u8; 24];

pub(super) fn acao(pos: (i16, i16), alvo: (i16, i16), speed: i32) -> Action {
    Action {
        pos_x: pos.0,
        pos_y: pos.1,
        effect: 0,
        speed,
        route: ROTA,
        target_x: alvo.0,
        target_y: alvo.1,
    }
}

pub(super) fn frame_action(pos: (i16, i16), target: (i16, i16), speed: i32, tick: u32) -> Vec<u8> {
    let action = acao(pos, target, speed);
    let mut frame = vec![0u8; Action::WIRE_LEN];
    action.encode_into(&mut frame).expect("corpo Action");
    Header {
        size: Action::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Action.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Action");
    encode_in_place(&mut frame, 0).expect("ofuscação Action");
    frame
}

#[test]
fn passo_valido_envia_action_ao_jogador_na_vista() {
    let (bind, _presenca) = servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    let antes = agora_ms();
    a.write_all(&frame_action((2116, 2100), (2118, 2100), 4, 77))
        .expect("Action");
    let (cabecalho_a, action_a) = ler_action(&mut a, 30000);
    assert_eq!(
        cabecalho_a.client_tick, 77,
        "resposta ao mover ecoa o pedido"
    );
    assert_eq!((action_a.pos_x, action_a.pos_y), (2118, 2100));
    assert_eq!((action_a.target_x, action_a.target_y), (2118, 2100));
    assert_eq!(action_a.speed, 4);
    assert_eq!(action_a.effect, 0);
    assert_eq!(action_a.route, ROTA);

    let (cabecalho_b, action_b) = ler_action(&mut b, 11);
    assert!(
        (antes..=agora_ms()).contains(&cabecalho_b.client_tick),
        "Action do GridMulticast usa o relógio do servidor"
    );
    assert_ne!(cabecalho_b.client_tick, 77);
    assert_eq!((action_b.pos_x, action_b.pos_y), (2118, 2100));
    assert_eq!((action_b.target_x, action_b.target_y), (2118, 2100));
    assert_eq!(action_b.speed, 4);
    assert_eq!(action_b.effect, 0);
    assert_eq!(action_b.route, ROTA);

    a.write_all(&frame_action((2118, 2100), (2116, 2100), 2, 78))
        .expect("segundo Action");
    let (cabecalho_a2, _) = ler_action(&mut a, 30000);
    assert_eq!(
        cabecalho_a2.client_tick, 78,
        "o mover não recebe Action duplicada da difusão"
    );
    drop(a);
    drop(b);
}

#[test]
fn passo_valido_cruza_a_vista_com_remove_e_create_mob_bilaterais() {
    let (bind, _presenca) = servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    a.write_all(&frame_action((2116, 2100), (2137, 2100), 21, 81))
        .expect("Action sair");
    let (_, action_a) = ler_action(&mut a, 30000);
    assert_eq!((action_a.target_x, action_a.target_y), (2137, 2100));
    ler_remove_mob(&mut a, 12, RemoveMob::OUT_OF_VIEW);

    let (_, action_b) = ler_action(&mut b, 11);
    assert_eq!((action_b.target_x, action_b.target_y), (2137, 2100));
    ler_remove_mob(&mut b, 11, RemoveMob::OUT_OF_VIEW);

    a.write_all(&frame_action((2137, 2100), (2116, 2100), 21, 82))
        .expect("Action voltar");
    let (_, action_volta_a) = ler_action(&mut a, 30000);
    assert_eq!(
        (action_volta_a.target_x, action_volta_a.target_y),
        (2116, 2100)
    );
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);

    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    let (_, action_volta_b) = ler_action(&mut b, 11);
    assert_eq!(
        (action_volta_b.target_x, action_volta_b.target_y),
        (2116, 2100)
    );
    drop(a);
    drop(b);
}
