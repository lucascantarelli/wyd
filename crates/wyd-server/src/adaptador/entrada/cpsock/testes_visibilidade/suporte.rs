//! Abertura de clientes e leitura de quadros dos testes de visibilidade.

use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    Action, CNFAccountLogin, CreateMob, PKInfo, RemoveMob, ReqTeleport, WirePayload,
};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, frame_login, ler_resposta};

pub(super) fn abrir(bind: &str, conta: &str) -> TcpStream {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login(conta, "teste1234"))
        .expect("login");
    let (opcode, _) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    stream
}

pub(super) fn abrir_com_cnf(bind: &str, conta: &str) -> (TcpStream, CNFAccountLogin) {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login(conta, "teste1234"))
        .expect("login");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    let cnf = CNFAccountLogin::decode_checked(&pacote).expect("CNFAccountLogin");
    (stream, cnf)
}

pub(super) fn selecionar(stream: &mut TcpStream) {
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(ler_resposta(stream).0, Opcode::CNFCharacterLogin.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::PKInfo.wire());
}

pub(super) fn frame_req_teleport(parm: i32, tick: u32, key_word: u8) -> Vec<u8> {
    let req = ReqTeleport { parm };
    let mut frame = vec![0u8; ReqTeleport::WIRE_LEN];
    req.encode_into(&mut frame).expect("corpo ReqTeleport");
    Header {
        size: ReqTeleport::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::ReqTeleport.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ReqTeleport");
    encode_in_place(&mut frame, key_word).expect("ofuscação ReqTeleport");
    frame
}

pub(super) fn ler_action(stream: &mut TcpStream, id: u16) -> (Header, Action) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::Action.wire());
    assert_eq!(pacote.len(), Action::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho Action");
    assert_eq!(cabecalho.id, id);
    let action = Action::decode_checked(&pacote).expect("Action");
    (cabecalho, action)
}

pub(super) fn ler_create_mob(stream: &mut TcpStream, id: u16, pos: (u16, u16), nome: &[u8]) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    assert_eq!(
        Header::decode(&pacote).expect("cabeçalho CreateMob").id,
        30000
    );
    let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
    assert_eq!(mob.mob_id, id);
    assert_eq!((mob.pos_x, mob.pos_y), pos);
    assert_eq!(mob.create_type, CreateMob::CREATE_NORMAL);
    assert_eq!(mob.name_bytes(), nome);
}

pub(super) fn ler_remove_mob(stream: &mut TcpStream, id: u16, tipo: i32) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::RemoveMob.wire());
    assert_eq!(pacote.len(), RemoveMob::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho RemoveMob").id, id);
    let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
    assert_eq!(remove.remove_type, tipo);
}

pub(super) fn ler_pk_info(stream: &mut TcpStream, id: u16, parm: i32) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::PKInfo.wire());
    assert_eq!(pacote.len(), PKInfo::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho PKInfo").id, id);
    assert_eq!(PKInfo::decode_checked(&pacote).expect("PKInfo").parm, parm);
}
