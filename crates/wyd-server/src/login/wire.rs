//! Fio do login CPSock: leitura de frame claro e as duas respostas de `_MSG_AccountLogin`.
//!
//! # De onde vem cada byte
//!
//! Tudo abaixo foi medido no cliente 7662 (`WYD.exe`, sha256 `04c9d2a1…`) e está registrado no
//! legado, que aqui é **referência de comportamento**, não fonte de verdade do projeto:
//! `deprecated/crates/wyd-server/src/cpsock/handshake.rs` (recusa),
//! `deprecated/crates/wyd-server/src/cpsock/mod.rs` (`reply`/`reply_with_body`),
//! `deprecated/docs/rust/evidencias/login-tela-handler-2026-11-14.md` (handler e cadeia de
//! desenho) e `deprecated/docs/rust/03-progresso.md` (BUG-01, medição no cliente real).
//!
//! - Toda resposta sai **ofuscada com o `KeyWord` do frame de entrada**; a ofuscação começa no
//!   deslocamento 4 (`crates/wyd-protocol/src/codec/keyword.rs`, `KEYWORD_OFFSET`), então
//!   `Size`/`KeyWord`/`CheckSum` são os únicos bytes claros do `HEADER`.
//! - Recusa: **um** `_MSG_AlreadyPlaying` (`0x011C`) header-only, 12 B, `HEADER.ID = 1`.
//! - Aceite: `_MSG_CNFAccountLogin` (`0x010A`) com `HEADER.ID = 30002` (`IDSelChar`) e o corpo
//!   `MSG_DBCNFAccountLogin` de 1996 B.
//!
//! # Por que conta inexistente e senha errada são indistinguíveis para o jogador
//!
//! O estágio de login do cliente (`0x4b3e83`) só desenha texto em dois braços, e os dois usam a
//! **mesma constante**:
//!
//! ```text
//! 4b4071  cmp ecx,0x11d      ; _MSG_DBAlreadyPlaying
//! 4b4077  je  0x4b408d       ; cai no mesmo rabo
//! 4b4082  cmp eax,0x11c      ; _MSG_AlreadyPlaying
//! 4b4087  jne 0x4b4126       ; qualquer outro opcode é ignorado
//! 4b408d  ...
//! 4b40b7  push 0xfa0         ; 4000 ms
//! 4b40bc  push 0x109aab8     ; id de mensagem — constante, sem payload
//! 4b40ca  call 0x404109      ; rotina de desenho
//! ```
//!
//! `0x109aab8` é o **registro 12** de `UI/strdef.bin` (base `0x109a4b8`, 128 B por registro →
//! offset de arquivo `0x600`). No cliente deste repositório o registro 12 está reescrito para
//! **"Usuário ou senha incorretos."** desde 2026-11-15 (`deprecated/tools/client/strdef-patch.mjs`,
//! veredito por OCR em `deprecated/docs/rust/evidencias/autenticacao-ocr-2026-11-15.md` §7); de
//! fábrica era "Conexão anterior finalizada. Tente novamente.".
//!
//! Busca de bytes no binário (`push 0x109aab8` = `68 b8 aa 09 01`) devolve **uma única**
//! ocorrência, em `0xb40bc` (VA `0x4b40bc`): não existe segundo texto de falha de credencial.
//! O outro literal próximo do login, "Falha ao tentar conectar." (registro 8, `0x109a8b8`), só é
//! empurrado no caminho de **conexão** (`0x4b383f` e `0x486447`, ambos `push 0x109a8b8` antes de
//! `0x404109`), nunca em resposta a `_MSG_AccountLogin`.
//!
//! Consequência de projeto: o servidor **não** inventa um texto que o cliente não sabe desenhar.
//! As duas falhas viajam idênticas (é o que o cliente desenha) e a distinção existe onde ela é
//! observável — no log (`reason=conta_inexistente` × `reason=senha_incorreta`). Distinguir os dois
//! na tela exigiria outro binário de cliente (registro 12 novo por caso), decisão de produto e não
//! de fio.

use std::io::{Read, Write};
use std::net::TcpStream;

use wyd_protocol::codec::checksum::{self, ChecksumPolicy};
use wyd_protocol::codec::keyword::{decode_in_place, encode_in_place};
use wyd_protocol::wire::header::{Header, HEADER_SIZE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::Erro;

/// `HEADER.ID` de `_MSG_CNFAccountLogin` (`IDSelChar` do `Basedef.h`).
pub const ID_SELCHAR: u16 = 30002;

/// Corpo de `MSG_DBCNFAccountLogin` (2008 B no fio − 12 B de `HEADER`).
pub const CORPO_CNF: usize = 1996;

/// Registro do `UI/strdef.bin` que o cliente desenha em `0x011C`/`0x011D`.
///
/// Serve de referência no código: o texto é **do cliente** (offset `0x600`), não do servidor.
pub const REGISTRO_DA_RECUSA: &str =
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

/// Frame já em claro: cabeçalho decodificado e corpo desofuscado.
#[derive(Debug, Clone)]
pub(crate) struct Pedido {
    /// `KeyWord` do frame de entrada — a resposta reusa a mesma chave.
    pub key_word: u8,
    /// `Type` do pacote (`Opcode::wire()`), lido do cabeçalho já desofuscado.
    pub opcode: Option<Opcode>,
    /// Pacote inteiro em claro, `HEADER` incluso.
    pub pacote: Vec<u8>,
}

/// Lê um frame inteiro e devolve o pacote em claro.
///
/// O `Size` vem do `HEADER` (que é sempre claro) e o resto é lido antes de desofuscar; o
/// checksum aditivo é conferido em política estrita, como no canal legado.
pub(crate) fn ler_frame(stream: &mut TcpStream) -> Result<Pedido, Erro> {
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).map_err(Erro::Io)?;
    // Só `Size` (0..2), `KeyWord` (2) e `CheckSum` (3) chegam em claro: a ofuscação começa no
    // deslocamento 4 (`KEYWORD_OFFSET`), então `Type`/`ID`/`ClientTick` só valem depois de
    // `decode_in_place`.
    let tamanho = usize::from(u16::from_le_bytes([head[0], head[1]]));
    if !(MIN_MESSAGE_SIZE..=MAX_MESSAGE_SIZE).contains(&tamanho) {
        return Err(Erro::Frame(format!("Size {tamanho} fora da faixa")));
    }
    let mut pacote = vec![0u8; tamanho];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    stream
        .read_exact(&mut pacote[HEADER_SIZE..])
        .map_err(Erro::Io)?;
    let calculado = decode_in_place(&mut pacote).map_err(|e| Erro::Frame(e.to_string()))?;
    checksum::verify(calculado, pacote[3], ChecksumPolicy::Strict)
        .map_err(|e| Erro::Frame(e.to_string()))?;
    let cabecalho = Header::decode(&pacote).map_err(|e| Erro::Frame(e.to_string()))?;
    Ok(Pedido {
        key_word: cabecalho.key_word,
        opcode: Opcode::from_wire(cabecalho.message_type),
        pacote,
    })
}

/// `_MSG_AlreadyPlaying` header-only — a recusa que a tela de login do cliente desenha.
///
/// **Uma só** para conta inexistente e senha errada: ver o cabeçalho deste módulo (`0x4b4071` e
/// `0x4b4082` convergem para o mesmo `push 0x109aab8`; o binário tem um único `push` desse id).
pub(crate) fn responder_recusa(stream: &mut TcpStream, key_word: u8) -> Result<(), Erro> {
    responder(
        stream,
        key_word,
        Opcode::AlreadyPlaying,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_AccountSecure` header-only (`0x0FDE`): PIN aceito.
pub(crate) fn responder_pin(stream: &mut TcpStream, key_word: u8) -> Result<(), Erro> {
    responder(
        stream,
        key_word,
        Opcode::AccountSecure,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_AccountSecureFail` header-only (`0x0FDF`): PIN recusado (o cliente desenha a recusa).
pub(crate) fn responder_pin_falha(stream: &mut TcpStream, key_word: u8) -> Result<(), Erro> {
    responder(
        stream,
        key_word,
        Opcode::AccountSecureFail,
        ID_RESPOSTA_SIMPLES,
        &[],
    )
}

/// `_MSG_CNFAccountLogin` com o corpo de 1996 B.
pub(crate) fn responder_cnf(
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
///
/// Roster e cofre zerados; `Unknow_28 = 1`, `Coin = 0` e o nome da conta em +1888. O layout é o
/// do `MSG_DBCNFAccountLogin` medido (`STRUCT_SELCHAR` de 840 B em +20, `Cargo[128]` em +860,
/// `Coin` em +1884, `AccountName` em +1888), não um formato novo.
#[must_use]
pub fn corpo_cnf(login: &str) -> Vec<u8> {
    let mut corpo = vec![0u8; CORPO_CNF];
    corpo[OFFSET_UNKNOW_28..OFFSET_UNKNOW_28 + 4].copy_from_slice(&1u32.to_le_bytes());
    // `STRUCT_SELCHAR` fica zerado: a conta não tem personagem no passo 0.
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
        // O texto é do cliente; o servidor não o transporta. Guardar o id evita "inventar" painel.
        assert!(REGISTRO_DA_RECUSA.starts_with("12"));
        assert_eq!(
            Opcode::AlreadyPlaying.wire(),
            0x011c,
            "braço 0x4b4082 do estágio de login"
        );
        // O outro braço do handler (`0x4b4071`, `cmp ecx,0x11d`) é `_MSG_StillPlaying` e cai no
        // mesmo `push`; não usamos, porque o texto desenhado seria o mesmo.
        assert_eq!(Opcode::StillPlaying.wire(), 0x011d);
    }
}
