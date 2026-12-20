//! Respostas de criação/exclusão de personagem (`0x0110`, `0x0112`, `0x011A`,
//! `0x011B`): sucesso com `STRUCT_SELCHAR` em `ID = 30001` ou falha header-only.

use wyd_protocol::payload::{
    CNFDeleteCharacter, CNFNewCharacter, DeleteCharacterFail, NewCharacterFail, SelChar,
    WirePayload,
};

use super::conexao::Escritor;
use super::resposta::{responder_payload_com_tick, ID_RESPOSTA_SIMPLES, ID_SELCHAR_ALT};
use super::Erro;

fn responder_cnf_alt<T: WirePayload>(
    escritor: &Escritor,
    key_word: u8,
    payload: &T,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_SELCHAR_ALT, 0, payload)
}

fn responder_header_only<T: WirePayload>(
    escritor: &Escritor,
    key_word: u8,
    payload: &T,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_RESPOSTA_SIMPLES, 0, payload)
}

/// `_MSG_CNFNewCharacter` (`0x0110`, 856 B) com a lista atualizada.
pub(super) fn responder_cnf_criacao(
    escritor: &Escritor,
    key_word: u8,
    sel: &SelChar,
) -> Result<(), Erro> {
    responder_cnf_alt(escritor, key_word, &CNFNewCharacter { sel: *sel })
}

/// `_MSG_CNFDeleteCharacter` (`0x0112`, 856 B) com a lista atualizada.
pub(super) fn responder_cnf_exclusao(
    escritor: &Escritor,
    key_word: u8,
    sel: &SelChar,
) -> Result<(), Erro> {
    responder_cnf_alt(escritor, key_word, &CNFDeleteCharacter { sel: *sel })
}

/// `_MSG_NewCharacterFail` (`0x011A`) header-only de 12 B.
pub(super) fn responder_falha_criacao(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder_header_only(escritor, key_word, &NewCharacterFail)
}

/// `_MSG_DeleteCharacterFail` (`0x011B`) header-only de 12 B.
pub(super) fn responder_falha_exclusao(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    responder_header_only(escritor, key_word, &DeleteCharacterFail)
}
