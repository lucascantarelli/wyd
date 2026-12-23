//! Frames e helpers dos testes de conversa de jogo no CPSock.

use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{CreateMob, MessageChat, MessagePanel, RemoveMob, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::super::resposta::CORPO_CNF;
use super::super::testes::{frame_character_login, frame_login, ler_resposta};
pub(super) use super::repo::servidor_com_conversa;

pub(super) fn abrir(bind: &str, conta: &str) -> TcpStream {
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
    assert_eq!(pacote.len(), HEADER_SIZE + CORPO_CNF);
    stream
}

pub(super) fn selecionar(stream: &mut TcpStream) {
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(ler_resposta(stream).0, Opcode::CNFCharacterLogin.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::PKInfo.wire());
}

pub(super) fn frame_chat(texto: &[u8]) -> Vec<u8> {
    let mut chat = MessageChat { text: [0u8; 128] };
    let n = texto.len().min(128);
    chat.text[..n].copy_from_slice(&texto[..n]);
    let mut frame = vec![0u8; MessageChat::WIRE_LEN];
    Header {
        size: MessageChat::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::MessageChat.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    chat.encode_into(&mut frame).expect("chat");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn frame_header_only(opcode: Opcode) -> Vec<u8> {
    let mut frame = vec![0u8; HEADER_SIZE];
    Header {
        size: HEADER_SIZE as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn enviar(stream: &mut TcpStream, texto: &[u8]) {
    stream.write_all(&frame_chat(texto)).expect("envia chat");
}

pub(super) fn ler_create_mob(stream: &mut TcpStream, id: u16, nome: &[u8]) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
    assert_eq!(mob.mob_id, id);
    assert_eq!(mob.name_bytes(), nome);
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::PKInfo.wire());
    assert_eq!(Header::decode(&pacote).expect("cabeçalho PKInfo").id, id);
    assert_eq!(
        wyd_protocol::payload::PKInfo::decode_checked(&pacote)
            .expect("PKInfo")
            .parm,
        wyd_protocol::payload::PKInfo::NORMAL
    );
}

pub(super) fn ler_remove_mob(stream: &mut TcpStream, id: u16, tipo: i32) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::RemoveMob.wire());
    assert_eq!(pacote.len(), RemoveMob::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, id);
    let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
    assert_eq!(remove.remove_type, tipo);
}

pub(super) fn ler_chat(stream: &mut TcpStream) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessageChat.wire());
    assert_eq!(pacote.len(), MessageChat::WIRE_LEN);
    MessageChat::decode_checked(&pacote)
        .expect("MessageChat")
        .text_bytes()
        .to_vec()
}

pub(super) fn texto_do_painel(pacote: &[u8]) -> String {
    let painel = MessagePanel::decode_checked(pacote).expect("MessagePanel");
    String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text)).into_owned()
}

pub(super) fn ler_painel(stream: &mut TcpStream) -> String {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessagePanel.wire());
    texto_do_painel(&pacote)
}

pub(super) fn conferir_painel(stream: &mut TcpStream, trecho: &str) {
    let texto = ler_painel(stream);
    assert!(
        texto.contains(trecho),
        "painel esperado com {trecho:?}, veio {texto:?}"
    );
}

pub(super) fn receber_ate_marcador(stream: &mut TcpStream, marcador: &[u8]) -> Vec<Vec<u8>> {
    let mut vistos = Vec::new();
    loop {
        let texto = ler_chat(stream);
        if texto == marcador {
            return vistos;
        }
        vistos.push(texto);
    }
}

/// Envia a linha e um marcador global na mesma conexão; devolve o que cada sessão
/// recebeu antes do marcador.
pub(super) fn rodar_canal(
    streams: &mut [TcpStream; 4],
    remetente: usize,
    linha: &[u8],
    marcador: &[u8],
) -> [Vec<Vec<u8>>; 4] {
    enviar(&mut streams[remetente], linha);
    let mut comando = b"/g ".to_vec();
    comando.extend_from_slice(marcador);
    enviar(&mut streams[remetente], &comando);
    std::array::from_fn(|indice| receber_ate_marcador(&mut streams[indice], marcador))
}

pub(super) fn contem(vistos: &[Vec<u8>], texto: &[u8]) -> bool {
    vistos.iter().any(|visto| visto == texto)
}
