//! Envio das respostas CPSock: recusa, `CNFAccountLogin`, `CNFCharacterLogin`,
//! `CreateMob` e `CharacterLoginFail`.
//!
//! Toda resposta sai ofuscada com o `KeyWord` do frame de entrada. A montagem dos
//! corpos fica em [`super::resposta_selecao`]; aqui ficam só cabeçalho, ofuscação
//! e escrita no socket.

use std::io::Write;
use std::net::TcpStream;

use wyd_protocol::codec::keyword::encode_in_place;
use wyd_protocol::payload::{Action, CNFCharacterLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::Erro;

pub(super) use super::resposta_selecao::{cnf_personagem, corpo_cnf, create_mob};

/// `HEADER.ID` de `_MSG_CNFAccountLogin` (`IDSelChar` do `Basedef.h`).
pub(super) const ID_SELCHAR: u16 = 30002;
/// `HEADER.ID` de cena (`ESCENE_FIELD`): `CNFCharacterLogin` e `CreateMob`.
pub(super) const ID_CENA: u16 = 30000;
/// Corpo de `MSG_DBCNFAccountLogin` (2008 B no fio − 12 B de `HEADER`).
pub(super) const CORPO_CNF: usize = 1996;
/// Registro do `UI/strdef.bin` que o cliente desenha em `0x011C`/`0x011D`.
pub(super) const REGISTRO_DA_RECUSA: &str =
    "12 (strdef.bin @0x600; hoje \"Usuário ou senha incorretos.\")";
/// `HEADER.ID` das respostas header-only (`reply` do legado usa 1).
const ID_RESPOSTA_SIMPLES: u16 = 1;

/// `_MSG_AlreadyPlaying` header-only — a recusa que a tela de login do cliente desenha.
pub(super) fn responder_recusa(stream: &mut TcpStream, key_word: u8) -> Result<(), Erro> {
    responder(
        stream,
        key_word,
        Opcode::AlreadyPlaying,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_CharacterLoginFail` (`0x0119`) header-only de 12 B.
pub(super) fn responder_falha_selecao(stream: &mut TcpStream, key_word: u8) -> Result<(), Erro> {
    responder(
        stream,
        key_word,
        Opcode::CharacterLoginFail,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_CNFAccountLogin` com o corpo de 1996 B e a lista de personagens.
pub(super) fn responder_cnf(
    stream: &mut TcpStream,
    key_word: u8,
    corpo: &[u8],
) -> Result<(), Erro> {
    debug_assert_eq!(corpo.len(), CORPO_CNF);
    responder(stream, key_word, Opcode::CNFAccountLogin, ID_SELCHAR, corpo)
}

/// `_MSG_CNFCharacterLogin` com o personagem selecionado.
pub(super) fn responder_cnf_personagem(
    stream: &mut TcpStream,
    key_word: u8,
    cnf: &CNFCharacterLogin,
) -> Result<(), Erro> {
    responder_payload_com_tick(stream, key_word, ID_CENA, 0, cnf)
}

/// `_MSG_CreateMob` do próprio personagem entrando na cena.
pub(super) fn responder_create_mob(
    stream: &mut TcpStream,
    key_word: u8,
    mob: &CreateMob,
) -> Result<(), Erro> {
    responder_payload_com_tick(stream, key_word, ID_CENA, 0, mob)
}

/// `_MSG_Action` com a posição resultante e o `ClientTick` do pedido.
pub(super) fn responder_action(
    stream: &mut TcpStream,
    key_word: u8,
    client_tick: u32,
    action: &Action,
) -> Result<(), Erro> {
    responder_payload_com_tick(stream, key_word, ID_CENA, client_tick, action)
}

/// Monta `HEADER` + corpo, ofusca com `key_word` e escreve.
fn responder(
    stream: &mut TcpStream,
    key_word: u8,
    opcode: Opcode,
    id: u16,
    corpo: &[u8],
) -> Result<(), Erro> {
    let tamanho = HEADER_SIZE + corpo.len();
    let size = u16::try_from(tamanho).map_err(|_| Erro::Frame("resposta grande".to_string()))?;
    let mut frame = vec![0u8; tamanho];
    Header {
        size,
        key_word,
        checksum: 0,
        message_type: opcode.wire(),
        id,
        client_tick: 0,
    }
    .encode(&mut frame)
    .map_err(|e| Erro::Frame(e.to_string()))?;
    frame[HEADER_SIZE..].copy_from_slice(corpo);
    encode_in_place(&mut frame, key_word).map_err(|e| Erro::Frame(e.to_string()))?;
    stream.write_all(&frame).map_err(Erro::Io)?;
    stream.flush().map_err(Erro::Io)
}

/// Monta um payload tipado completo (cabeçalho + corpo), ofusca e escreve.
fn responder_payload_com_tick<T: WirePayload>(
    stream: &mut TcpStream,
    key_word: u8,
    id: u16,
    client_tick: u32,
    payload: &T,
) -> Result<(), Erro> {
    let size =
        u16::try_from(T::WIRE_LEN).map_err(|_| Erro::Frame("resposta grande".to_string()))?;
    let mut frame = vec![0u8; T::WIRE_LEN];
    Header {
        size,
        key_word,
        checksum: 0,
        message_type: T::OPCODE.wire(),
        id,
        client_tick,
    }
    .encode(&mut frame)
    .map_err(|e| Erro::Frame(e.to_string()))?;
    payload
        .encode_into(&mut frame)
        .map_err(|e| Erro::Frame(e.to_string()))?;
    encode_in_place(&mut frame, key_word).map_err(|e| Erro::Frame(e.to_string()))?;
    stream.write_all(&frame).map_err(Erro::Io)?;
    stream.flush().map_err(Erro::Io)
}
