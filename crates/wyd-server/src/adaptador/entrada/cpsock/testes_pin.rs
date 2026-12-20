use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::autenticacao::AccountSecure;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, contas_de_teste, frame_character_login, ler_resposta, subir_com};
use crate::adaptador::saida::arquivo::contas::{self, Contas};
use crate::dominio::pin::{ErroPin, ResultadoPin};

fn contas_com_pin(pin: &str) -> Arc<Contas> {
    let senha = contas::hash_de_senha("teste1234").expect("hash senha");
    let pin_hash = contas::hash_de_pin(pin).expect("hash pin");
    Arc::new(Contas::de_texto(&format!("teste01:{senha}:{pin_hash}\n")).expect("fonte com PIN"))
}

fn frame_pin(digitos: &[u8], change: i32, key_word: u8) -> Vec<u8> {
    let mut token = [0u8; 6];
    let n = digitos.len().min(6);
    token[..n].copy_from_slice(&digitos[..n]);
    let secure = AccountSecure {
        numeric_token: token,
        unknown: [0u8; 10],
        change_numeric: change,
    };
    let mut frame = vec![0u8; AccountSecure::WIRE_LEN];
    secure.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountSecure::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::AccountSecure.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, key_word).expect("ofuscação");
    frame
}

fn frame_sem_corpo(opcode: Opcode) -> Vec<u8> {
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

pub(super) fn enviar_pin(stream: &mut TcpStream, digitos: &[u8], change: i32) {
    stream
        .write_all(&frame_pin(digitos, change, 0))
        .expect("envia AccountSecure");
}

fn conn_fecha(stream: &mut TcpStream) -> bool {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    let mut sonda = [0u8; 1];
    matches!(stream.read(&mut sonda), Ok(0))
}

#[test]
fn pin_certo_recebe_account_secure_header_only_e_abre_selecao() {
    let bind = subir_com(contas_com_pin("4321"), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"4321\0\0", 0);
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::AccountSecure.wire());
    assert_eq!(opcode, 0x0fde);
    assert_eq!(pacote.len(), HEADER_SIZE, "aceite header-only de 12 B");
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 1);

    stream
        .write_all(&frame_character_login(0, 0))
        .expect("CharacterLogin");
    let (opcode2, pacote2) = ler_resposta(&mut stream);
    assert_eq!(opcode2, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote2.len(), HEADER_SIZE);
}

#[test]
fn pin_errado_recebe_account_secure_fail_com_motivo_e_fecha() {
    let bind = subir_com(contas_com_pin("4321"), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"0000\0\0", 0);
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(opcode, 0x0fdf);
    assert_eq!(pacote.len(), HEADER_SIZE + 1, "cabeçalho + motivo");
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 1);
    assert_eq!(pacote[HEADER_SIZE], 2, "PinIncorreto");
    assert!(conn_fecha(&mut stream), "recusa fecha a conexão");

    let (mut ok, _) = abrir_login(&bind);
    enviar_pin(&mut ok, b"4321\0\0", 0);
    assert_eq!(ler_resposta(&mut ok).0, Opcode::AccountSecure.wire());
}

#[test]
fn selecao_antes_do_pin_recebe_account_secure_fail() {
    let bind = subir_com(contas_com_pin("4321"), None);
    let frames = [
        frame_character_login(0, 0),
        frame_sem_corpo(Opcode::CreateCharacter),
        frame_sem_corpo(Opcode::DeleteCharacter),
    ];
    for frame in frames {
        let (mut stream, _) = abrir_login(&bind);
        stream.write_all(&frame).expect("seleção antes do PIN");
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::AccountSecureFail.wire());
        assert_eq!(pacote.len(), HEADER_SIZE + 1);
        assert_eq!(pacote[HEADER_SIZE], 2);
        assert!(conn_fecha(&mut stream));
    }
}

#[test]
fn conta_sem_pin_vai_para_selecao_sem_account_secure() {
    let bind = subir_com(contas_de_teste(), None);
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(0, 0))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
}

#[test]
fn resposta_e_rotulos_nao_carregam_o_pin() {
    let pin = "918273";
    let bind = subir_com(contas_com_pin(pin), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"000000", 0);
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + 1, "resposta só tem o motivo");
    assert_eq!(&pacote[HEADER_SIZE..], &[2]);
    assert!(!format!("{pacote:?}").contains(pin));
    for erro in [
        ErroPin::Formato,
        ErroPin::Incorreto,
        ErroPin::Bloqueado,
        ErroPin::TrocaNaoArmada,
    ] {
        let texto = format!("{} {erro}", erro.como_str());
        assert!(
            !texto.contains(pin),
            "PIN não pode ir para log nem erro: {texto}"
        );
    }
    for resultado in [
        ResultadoPin::Conferido,
        ResultadoPin::Cadastrado,
        ResultadoPin::Alterado,
    ] {
        assert!(!resultado.como_str().contains(pin));
    }
}

#[test]
fn pin_duplicado_do_alterar_aceita_prefixo_com_cauda_repetida() {
    let bind = subir_com(contas_com_pin("8642"), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"864286", 0);
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::AccountSecure.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);

    let (mut errado, _) = abrir_login(&bind);
    enviar_pin(&mut errado, b"864285", 0);
    let (opcode, pacote) = ler_resposta(&mut errado);
    assert_eq!(opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(pacote[HEADER_SIZE], 2);
    assert!(conn_fecha(&mut errado));
}

#[test]
fn primeira_entrada_cadastra_pin_e_proxima_conexao_exige() {
    let bind = subir_com(contas_de_teste(), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"9876\0\0", 0);
    assert_eq!(ler_resposta(&mut stream).0, Opcode::AccountSecure.wire());

    let (mut errado, _) = abrir_login(&bind);
    enviar_pin(&mut errado, b"0000\0\0", 0);
    assert_eq!(
        ler_resposta(&mut errado).0,
        Opcode::AccountSecureFail.wire()
    );
    assert!(conn_fecha(&mut errado));

    let (mut ok, _) = abrir_login(&bind);
    enviar_pin(&mut ok, b"9876\0\0", 0);
    assert_eq!(ler_resposta(&mut ok).0, Opcode::AccountSecure.wire());
}

#[test]
fn cinco_falhas_bloqueiam_e_pin_certo_recebe_pin_bloqueado() {
    let bind = subir_com(contas_com_pin("4321"), None);
    for tentativa in 0..5 {
        let (mut stream, _) = abrir_login(&bind);
        enviar_pin(&mut stream, b"0000\0\0", 0);
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::AccountSecureFail.wire());
        let esperado = if tentativa == 4 { 3 } else { 2 };
        assert_eq!(pacote[HEADER_SIZE], esperado, "falha {tentativa}");
        assert!(conn_fecha(&mut stream));
    }
    let (mut bloqueado, _) = abrir_login(&bind);
    enviar_pin(&mut bloqueado, b"4321\0\0", 0);
    let (opcode, pacote) = ler_resposta(&mut bloqueado);
    assert_eq!(opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(pacote[HEADER_SIZE], 3, "PinBloqueado");
    assert!(conn_fecha(&mut bloqueado));
}

#[test]
fn troca_real_verifica_atual_e_grava_novo_apos_alterar() {
    let bind = subir_com(contas_com_pin("1234"), None);
    let (mut stream, _) = abrir_login(&bind);
    enviar_pin(&mut stream, b"1234\0\0", 0);
    assert_eq!(ler_resposta(&mut stream).0, Opcode::AccountSecure.wire());
    enviar_pin(&mut stream, b"5678\0\0", 1);
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::AccountSecure.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
    stream
        .write_all(&frame_character_login(0, 0))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CharacterLoginFail.wire(),
        "troca concluída libera a seleção"
    );

    let (mut antigo, _) = abrir_login(&bind);
    enviar_pin(&mut antigo, b"1234\0\0", 0);
    assert_eq!(
        ler_resposta(&mut antigo).0,
        Opcode::AccountSecureFail.wire()
    );
    assert!(conn_fecha(&mut antigo));

    let (mut novo, _) = abrir_login(&bind);
    enviar_pin(&mut novo, b"5678\0\0", 0);
    assert_eq!(ler_resposta(&mut novo).0, Opcode::AccountSecure.wire());
}

#[test]
fn recusa_troca_sem_verificar_change_invalido_ou_pin_novo_invalido() {
    let bind = subir_com(contas_com_pin("1234"), None);
    for frame in [
        frame_pin(b"5678\0\0", 1, 0),
        frame_pin(b"5678\0\0", 2, 0),
        frame_pin(b"5678\0\0", -1, 0),
        frame_pin(b"12\0\0\0\0", 0, 0),
        frame_pin(b"12a4\0\0", 0, 0),
        frame_sem_corpo(Opcode::AccountSecure),
    ] {
        let (mut stream, _) = abrir_login(&bind);
        stream.write_all(&frame).expect("frame inválido");
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::AccountSecureFail.wire());
        assert_eq!(pacote.len(), HEADER_SIZE + 1);
        assert_eq!(pacote[HEADER_SIZE], 2);
        assert!(conn_fecha(&mut stream));
    }

    let (mut invalido, _) = abrir_login(&bind);
    enviar_pin(&mut invalido, b"1234\0\0", 0);
    assert_eq!(ler_resposta(&mut invalido).0, Opcode::AccountSecure.wire());
    enviar_pin(&mut invalido, b"12\0\0\0\0", 1);
    let (opcode, pacote) = ler_resposta(&mut invalido);
    assert_eq!(opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + 1);
    assert_eq!(pacote[HEADER_SIZE], 2);
    assert!(conn_fecha(&mut invalido));

    let (mut atual, _) = abrir_login(&bind);
    enviar_pin(&mut atual, b"1234\0\0", 0);
    assert_eq!(ler_resposta(&mut atual).0, Opcode::AccountSecure.wire());
}
