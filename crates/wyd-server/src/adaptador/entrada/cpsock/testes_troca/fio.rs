//! Frames e servidores CPSock do teste de troca de canal.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::{decode_in_place, encode_in_place};
use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::{MessageWhisper, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use super::super::testes::{contas_de_teste, frame_character_login, ler_resposta, subir_com};
use super::repo::{CheckpointOk, RepoCompartilhado, CHAVE, CONTA};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::infra::relogio::RelogioDeParedeSistema;
use crate::porta::repositorio_sessao::RepositorioSessao;

pub(super) fn agora() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0)
}

pub(super) fn servidor(numero: i16, repo: Arc<RepoCompartilhado>) -> String {
    let sessoes = SessoesDoCanal::com_checkpoint(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, numero).expect("canal"),
        Arc::new(CheckpointOk),
    )
    .com_chave_de_troca(Some(CHAVE.to_owned()))
    .com_relogio(Arc::new(RelogioDeParedeSistema));
    subir_com(contas_de_teste(), Some(Arc::new(sessoes)))
}

pub(super) fn frame_whisper(destinatario: &str, texto: &str) -> Vec<u8> {
    let mut whisper = MessageWhisper {
        mob_name: [0u8; 16],
        text: [0u8; 128],
        color: [0u8; 4],
    };
    let nome = destinatario.as_bytes();
    let n = nome.len().min(16);
    whisper.mob_name[..n].copy_from_slice(&nome[..n]);
    let argumento = texto.as_bytes();
    let m = argumento.len().min(128);
    whisper.text[..m].copy_from_slice(&argumento[..m]);
    let mut frame = vec![0u8; MessageWhisper::WIRE_LEN];
    Header {
        size: MessageWhisper::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::MessageWhisper.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    whisper.encode_into(&mut frame).expect("whisper");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn frame_login_token(token: &str) -> Vec<u8> {
    let mut nome = [0u8; 16];
    nome[..CONTA.len()].copy_from_slice(CONTA.as_bytes());
    let mut zero = [0u8; 52];
    zero[..token.len()].copy_from_slice(token.as_bytes());
    let login = AccountLogin {
        account_password: [0u8; 12],
        account_name: nome,
        zero,
        client_version: i32::from(PROTOCOL_VERSION),
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("login");
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::AccountLogin.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

fn ler_pacote(stream: &mut TcpStream) -> Vec<u8> {
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    pacote
}

pub(super) fn conectar_com_frame(bind: &str, frame: &[u8]) -> (TcpStream, Vec<u8>) {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(frame).expect("frame");
    let pacote = ler_pacote(&mut stream);
    (stream, pacote)
}

pub(super) fn ler_entrada_em_cena(stream: &mut TcpStream, slot: i32) {
    let (opcode_cnf, pacote_cnf) = ler_resposta(stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    let cnf = wyd_protocol::payload::CNFCharacterLogin::decode_checked(&pacote_cnf)
        .expect("CNFCharacterLogin");
    assert_eq!(cnf.slot, u16::try_from(slot).expect("slot"));
    let (opcode_mob, pacote_mob) = ler_resposta(stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    let mob = wyd_protocol::payload::CreateMob::decode_checked(&pacote_mob).expect("CreateMob");
    assert_eq!(&mob.mob_name[..8], &cnf.mob.mob_name[..8]);
    let (opcode_pk, pacote_pk) = ler_resposta(stream);
    assert_eq!(opcode_pk, Opcode::PKInfo.wire());
    let pk = wyd_protocol::payload::PKInfo::decode_checked(&pacote_pk).expect("PKInfo");
    assert_eq!(pk.parm, wyd_protocol::payload::PKInfo::NORMAL);
}

pub(super) fn selecionar_personagem(stream: &mut TcpStream, slot: i32) {
    stream
        .write_all(&frame_character_login(slot, 1))
        .expect("CharacterLogin");
    ler_entrada_em_cena(stream, slot);
}
