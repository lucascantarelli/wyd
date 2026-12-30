//! Envio das respostas CPSock: recusa, `CNFAccountLogin`, `CNFCharacterLogin`,
//! `CreateMob`, `Action`, `MessageChat`, `MessagePanel` e `CharacterLoginFail`.
//!
//! Toda resposta sai ofuscada com o `KeyWord` informado e escrita pelo
//! [`Escritor`] serializado da conexão. A montagem dos corpos de seleção fica em
//! [`super::resposta_selecao`]; aqui ficam só cabeçalho, ofuscação e escrita.

use std::time::Duration;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::motivo::CodigoRecusa;
use wyd_protocol::payload::{
    Action, CNFCharacterLogin, CreateMob, DBCNFServerChange, MessageChat, MessagePanel, WirePayload,
};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::conexao::Escritor;
use super::Erro;

pub(super) use super::resposta_selecao::{
    cnf_personagem, corpo_cnf, create_mob, selchar_de_personagens,
};

/// `HEADER.ID` de `_MSG_CNFAccountLogin` (`IDSelChar` do `Basedef.h`).
pub(super) const ID_SELCHAR: u16 = 30002;
/// `HEADER.ID` de cena (`ESCENE_FIELD`): `CNFCharacterLogin` e `CreateMob`.
pub(super) const ID_CENA: u16 = 30000;
/// `HEADER.ID` de `CNFNewCharacter`/`CNFDeleteCharacter` (`ESCENE_FIELD + 1`).
pub(super) const ID_SELCHAR_ALT: u16 = 30001;
/// Corpo de `MSG_DBCNFAccountLogin` (2008 B no fio − 12 B de `HEADER`).
pub(super) const CORPO_CNF: usize = 1996;
/// Registro do `UI/strdef.bin` que o cliente desenha em `0x011C`/`0x011D`.
pub(super) const REGISTRO_DA_RECUSA: &str =
    "12 (strdef.bin @0x600; hoje \"Usuário ou senha incorretos.\")";
/// `HEADER.ID` das respostas header-only (`reply` do legado usa 1).
pub(super) const ID_RESPOSTA_SIMPLES: u16 = 1;

/// `_MSG_AlreadyPlaying` header-only — a recusa que a tela de login do cliente desenha.
pub(super) fn responder_recusa(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder(
        escritor,
        key_word,
        Opcode::AlreadyPlaying,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_CharacterLoginFail` (`0x0119`) header-only de 12 B.
pub(super) fn responder_falha_selecao(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder(
        escritor,
        key_word,
        Opcode::CharacterLoginFail,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_CNFCharacterLogout` (`0x0116`) header-only de 12 B: aceite do
/// `_MSG_CharacterLogout` (`0x0215`) que devolve o cliente à seleção de personagem.
pub(super) fn responder_logout(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder(
        escritor,
        key_word,
        Opcode::CNFCharacterLogout,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_AccountSecure` (`0x0FDE`) header-only de 12 B: aceite do PIN.
pub(super) fn responder_account_secure(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder(
        escritor,
        key_word,
        Opcode::AccountSecure,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_AccountSecureFail` (`0x0FDF`) com o motivo no trailer de 1 byte (13 B).
pub(super) fn responder_falha_pin(
    escritor: &Escritor,
    key_word: u8,
    motivo: CodigoRecusa,
) -> Result<(), Erro> {
    responder(
        escritor,
        key_word,
        Opcode::AccountSecureFail,
        ID_RESPOSTA_SIMPLES,
        &[motivo.byte()],
    )
}

/// `_MSG_CNFAccountLogin` com o corpo de 1996 B e a lista de personagens.
pub(super) fn responder_cnf(escritor: &Escritor, key_word: u8, corpo: &[u8]) -> Result<(), Erro> {
    debug_assert_eq!(corpo.len(), CORPO_CNF);
    responder(
        escritor,
        key_word,
        Opcode::CNFAccountLogin,
        ID_SELCHAR,
        corpo,
    )
}

/// `_MSG_CNFCharacterLogin` com o personagem selecionado.
pub(super) fn responder_cnf_personagem(
    escritor: &Escritor,
    key_word: u8,
    cnf: &CNFCharacterLogin,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_CENA, 0, cnf)
}

/// `_MSG_CreateMob` do próprio personagem entrando na cena.
pub(super) fn responder_create_mob(
    escritor: &Escritor,
    key_word: u8,
    mob: &CreateMob,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_CENA, 0, mob)
}

/// `_MSG_Action` com a posição resultante e o `ClientTick` do pedido.
pub(super) fn responder_action(
    escritor: &Escritor,
    key_word: u8,
    client_tick: u32,
    action: &Action,
) -> Result<(), Erro> {
    escrever_payload_com_tick(
        escritor,
        key_word,
        ID_CENA,
        client_tick,
        action,
        Some(super::despacho::PRAZO_DESPACHO),
    )
}

/// `_MSG_Action` iniciado pelo servidor (`teleporte`): `HEADER.ID` do mob e
/// `ClientTick` do relógio do servidor, como `GetAction` (`GetFunc.cpp:1365`).
pub(super) fn responder_action_servidor(
    escritor: &Escritor,
    key_word: u8,
    id: u16,
    client_tick: u32,
    action: &Action,
) -> Result<(), Erro> {
    escrever_payload_com_tick(
        escritor,
        key_word,
        id,
        client_tick,
        action,
        Some(super::despacho::PRAZO_DESPACHO),
    )
}

/// `_MSG_DBCNFServerChange` com a conta e o token opaco da troca de canal.
pub(super) fn responder_server_change(
    escritor: &Escritor,
    key_word: u8,
    id: u16,
    payload: &DBCNFServerChange,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, id, 0, payload)
}

fn montar_painel(texto: &str) -> Result<MessagePanel, Erro> {
    let mut painel = MessagePanel { text: [0u8; 128] };
    crate::dominio::encodacao::preencher_nome_truncado(&mut painel.text, texto)
        .map_err(|erro| Erro::Frame(erro.to_string()))?;
    Ok(painel)
}

/// `_MSG_MessagePanel` com mensagem curta em CP1252 para o cliente.
pub(super) fn responder_mensagem_painel(
    escritor: &Escritor,
    key_word: u8,
    texto: &str,
) -> Result<(), Erro> {
    let painel = montar_painel(texto)?;
    responder_payload_com_tick(escritor, key_word, 0, 0, &painel)
}

/// `_MSG_MessagePanel` de broadcast com teto de espera da escrita.
pub(super) fn responder_mensagem_painel_com_limite(
    escritor: &Escritor,
    key_word: u8,
    texto: &str,
    limite: Duration,
) -> Result<(), Erro> {
    let painel = montar_painel(texto)?;
    escrever_payload_com_tick(escritor, key_word, 0, 0, &painel, Some(limite))
}

/// `_MSG_MessageChat` com a linha social entregue ao cliente.
pub(super) fn responder_mensagem_chat(
    escritor: &Escritor,
    key_word: u8,
    chat: &MessageChat,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, 0, 0, chat)
}

/// `_MSG_MessageChat` de chat com teto de espera da escrita.
pub(super) fn responder_mensagem_chat_com_limite(
    escritor: &Escritor,
    key_word: u8,
    chat: &MessageChat,
    limite: Duration,
) -> Result<(), Erro> {
    escrever_payload_com_tick(escritor, key_word, 0, 0, chat, Some(limite))
}

/// Monta `HEADER` + corpo, ofusca com `key_word` e escreve.
pub(super) fn responder(
    escritor: &Escritor,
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
    escritor.escrever(&frame)
}

/// Monta um payload tipado completo (cabeçalho + corpo), ofusca e escreve.
pub(super) fn responder_payload_com_tick<T: WirePayload>(
    escritor: &Escritor,
    key_word: u8,
    id: u16,
    client_tick: u32,
    payload: &T,
) -> Result<(), Erro> {
    escrever_payload_com_tick(escritor, key_word, id, client_tick, payload, None)
}

pub(super) fn escrever_payload_com_tick<T: WirePayload>(
    escritor: &Escritor,
    key_word: u8,
    id: u16,
    client_tick: u32,
    payload: &T,
    limite: Option<Duration>,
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
    match limite {
        Some(limite) => escritor.escrever_com_limite(&frame, limite),
        None => escritor.escrever(&frame),
    }
}
