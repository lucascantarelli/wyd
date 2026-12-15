//! Respostas medidas de `_MSG_AccountLogin`: recusa header-only e `CNFAccountLogin`.
//!
//! Toda resposta sai ofuscada com o `KeyWord` do frame de entrada. A recusa é um só
//! `_MSG_AlreadyPlaying` (`0x011C`) header-only, 12 B, para conta inexistente e senha errada:
//! o cliente 7662 só tem um texto de falha de credencial (registro 12 do `strdef.bin`).
//! O aceite é `_MSG_CNFAccountLogin` (`0x010A`) com `HEADER.ID = 30002` (`IDSelChar`) e o
//! corpo `MSG_DBCNFAccountLogin` de 1996 B.

use std::io::Write;
use std::net::TcpStream;

use wyd_protocol::codec::keyword::encode_in_place;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::Erro;

/// `HEADER.ID` de `_MSG_CNFAccountLogin` (`IDSelChar` do `Basedef.h`).
pub(super) const ID_SELCHAR: u16 = 30002;
/// Corpo de `MSG_DBCNFAccountLogin` (2008 B no fio − 12 B de `HEADER`).
pub(super) const CORPO_CNF: usize = 1996;
/// Registro do `UI/strdef.bin` que o cliente desenha em `0x011C`/`0x011D`.
pub(super) const REGISTRO_DA_RECUSA: &str =
    "12 (strdef.bin @0x600; hoje \"Usuário ou senha incorretos.\")";
/// `Unknow_28 = 1` — o "não recriar as poções iniciais" do porte Go.
const OFFSET_UNKNOW_28: usize = 16;
/// `STRUCT_SELCHAR` (840 B, quatro slots) dentro do corpo.
const OFFSET_SELCHAR: usize = 20;
/// Tamanho de `STRUCT_SELCHAR`.
const SELCHAR_LEN: usize = 840;
/// `Coin` da conta dentro do corpo.
const OFFSET_COIN: usize = 1884;
/// Nome da conta dentro do corpo (`AccountName[16]`).
const OFFSET_NOME: usize = 1888;
/// `NAME_LENGTH` do cliente.
const NOME_LEN: usize = 16;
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

/// `_MSG_CNFAccountLogin` com o corpo de 1996 B.
pub(super) fn responder_cnf(
    stream: &mut TcpStream,
    key_word: u8,
    corpo: &[u8],
) -> Result<(), Erro> {
    responder(stream, key_word, Opcode::CNFAccountLogin, ID_SELCHAR, corpo)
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
    let cabecalho = Header {
        size,
        key_word,
        checksum: 0,
        message_type: opcode.wire(),
        id,
        client_tick: 0,
    };
    cabecalho
        .encode(&mut frame)
        .map_err(|e| Erro::Frame(e.to_string()))?;
    frame[HEADER_SIZE..].copy_from_slice(corpo);
    encode_in_place(&mut frame, key_word).map_err(|e| Erro::Frame(e.to_string()))?;
    stream.write_all(&frame).map_err(Erro::Io)?;
    stream.flush().map_err(Erro::Io)
}

/// Corpo do `_MSG_CNFAccountLogin` para uma conta **sem personagem**.
#[must_use]
pub(super) fn corpo_cnf(login: &str) -> Vec<u8> {
    let mut corpo = vec![0u8; CORPO_CNF];
    corpo[OFFSET_UNKNOW_28..OFFSET_UNKNOW_28 + 4].copy_from_slice(&1u32.to_le_bytes());
    debug_assert_eq!(OFFSET_SELCHAR + SELCHAR_LEN, 860);
    corpo[OFFSET_COIN..OFFSET_COIN + 4].copy_from_slice(&0i32.to_le_bytes());
    let nome = login.as_bytes();
    let limite = nome.len().min(NOME_LEN);
    corpo[OFFSET_NOME..OFFSET_NOME + limite].copy_from_slice(&nome[..limite]);
    corpo
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_cnf_tem_o_layout_medido() {
        let corpo = corpo_cnf("teste01");
        assert_eq!(corpo.len(), CORPO_CNF);
        assert_eq!(&corpo[16..20], &1u32.to_le_bytes(), "Unknow_28 = 1");
        assert_eq!(&corpo[20..860], vec![0u8; 840].as_slice(), "selchar zerado");
        assert_eq!(&corpo[1884..1888], &0i32.to_le_bytes(), "Coin");
        assert_eq!(&corpo[1888..1895], b"teste01");
        assert_eq!(&corpo[1895..1904], &[0u8; 9], "resto do campo de 16 B");
    }

    #[test]
    fn corpo_cnf_trunca_o_nome_no_campo_de_16() {
        let corpo = corpo_cnf("conta_com_nome_longo");
        assert_eq!(&corpo[1888..1904], b"conta_com_nome_l");
        assert_eq!(corpo.len(), CORPO_CNF);
    }

    #[test]
    fn registro_da_recusa_aponta_para_o_texto_do_cliente() {
        assert!(REGISTRO_DA_RECUSA.starts_with("12"));
        assert_eq!(Opcode::AlreadyPlaying.wire(), 0x011c);
        assert_eq!(Opcode::StillPlaying.wire(), 0x011d);
    }
}
