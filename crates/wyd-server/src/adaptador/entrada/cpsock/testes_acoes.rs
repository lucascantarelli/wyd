use std::io::Write;
use std::net::TcpStream;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{MessagePanel, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_selecao::{personagem, servidor_com_papel};
use crate::dominio::canal_regras::PapelDoCanal;

const PVP: [Opcode; 5] = [
    Opcode::Attack,
    Opcode::AttackOne,
    Opcode::AttackTwo,
    Opcode::PKMode,
    Opcode::ReqRanking,
];

const LOJA_PESSOAL: [Opcode; 4] = [
    Opcode::SendAutoTrade,
    Opcode::ReqTradeList,
    Opcode::ReqBuy,
    Opcode::CreateMobTrade,
];

fn frame_opcode(opcode: Opcode) -> Vec<u8> {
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

fn texto_do_painel(pacote: &[u8]) -> String {
    let painel = MessagePanel::decode_checked(pacote).expect("MessagePanel");
    String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text)).into_owned()
}

fn selecionar(stream: &mut TcpStream) {
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(ler_resposta(stream).0, Opcode::CNFCharacterLogin.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::CreateMob.wire());
}

fn enviar_loja_sem_resposta(stream: &mut TcpStream) {
    for opcode in LOJA_PESSOAL {
        stream.write_all(&frame_opcode(opcode)).expect("loja");
    }
}

#[test]
fn canal_normal_libera_pvp_e_bloqueia_loja_pessoal_no_fio() {
    let (bind, _repo, _liberacao) =
        servidor_com_papel(vec![personagem(3, "Caçadora", 33)], PapelDoCanal::Normal);
    let (mut stream, _) = abrir_login(&bind);
    selecionar(&mut stream);

    // PvP liberado no canal normal: os opcodes não recebem painel de recusa.
    for opcode in PVP {
        stream.write_all(&frame_opcode(opcode)).expect("PvP");
    }
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "PvP não pode emitir resposta do gate"
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());

    // Loja pessoal bloqueada fora do canal verde.
    for opcode in LOJA_PESSOAL {
        stream.write_all(&frame_opcode(opcode)).expect("loja");
        let (resposta_opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(resposta_opcode, Opcode::MessagePanel.wire(), "{opcode:?}");
        assert!(
            texto_do_painel(&pacote).contains("Loja pessoal"),
            "{opcode:?}: {}",
            texto_do_painel(&pacote)
        );
    }

    // A sessão continua viva depois das recusas.
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire()
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
}

#[test]
fn canal_verde_bloqueia_pvp_e_libera_loja_pessoal_no_fio() {
    let (bind, _repo, _liberacao) =
        servidor_com_papel(vec![personagem(3, "Caçadora", 33)], PapelDoCanal::Verde);
    let (mut stream, _) = abrir_login(&bind);
    selecionar(&mut stream);

    for opcode in PVP {
        stream.write_all(&frame_opcode(opcode)).expect("PvP");
        let (resposta_opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(resposta_opcode, Opcode::MessagePanel.wire(), "{opcode:?}");
        assert!(
            texto_do_painel(&pacote).contains("PvP"),
            "{opcode:?}: {}",
            texto_do_painel(&pacote)
        );
    }

    // Loja pessoal liberada no canal verde: sem painel, o próximo frame é o login.
    enviar_loja_sem_resposta(&mut stream);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "loja pessoal não pode emitir resposta do gate no canal verde"
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
}
