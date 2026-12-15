//! Apoio comum dos e2e de login CPSock: monta `_MSG_AccountLogin` e lê a resposta do processo real.
//!
//! Os testes de instância única e dos dois canais usam os mesmos bytes do cliente e a mesma sonda
//! de conexão; cada arquivo de caso cuida só do processo e das asserções que lhe pertencem.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::codec::keyword::{decode_in_place, encode_in_place};
use wyd_protocol::payload::auth::AccountLogin;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::PROTOCOL_VERSION;

pub(crate) const CONTA: &str = "teste01";
pub(crate) const SENHA: &str = "teste1234";
pub(crate) const CORPO_CNF: usize = 1996;

/// Monta `_MSG_AccountLogin` com versão e opcode explícitos (ofuscado, `KeyWord` 0).
pub(crate) fn montar_login(conta: &str, senha: &str, versao: i32, opcode: u16) -> Vec<u8> {
    let mut nome = [0u8; 16];
    let n = conta.len().min(16);
    nome[..n].copy_from_slice(&conta.as_bytes()[..n]);
    let mut senha_bytes = [0u8; 12];
    let s = senha.len().min(12);
    senha_bytes[..s].copy_from_slice(&senha.as_bytes()[..s]);
    let login = AccountLogin {
        account_password: senha_bytes,
        account_name: nome,
        zero: [0u8; 52],
        client_version: versao,
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode,
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Frame de `_MSG_AccountLogin` como o cliente manda.
pub(crate) fn frame_login(conta: &str, senha: &str) -> Vec<u8> {
    montar_login(
        conta,
        senha,
        i32::from(PROTOCOL_VERSION),
        AccountLogin::OPCODE.wire(),
    )
}

/// Resultado de uma tentativa de login no fio.
pub(crate) struct Resposta {
    /// Conexão ainda aberta depois do pacote (sem FIN do servidor).
    pub(crate) conexao_aberta: bool,
    /// `Type` da resposta, já desofuscado.
    pub(crate) opcode: u16,
    /// Pacote claro completo (`HEADER` + corpo).
    pub(crate) pacote: Vec<u8>,
}

/// Manda INITCODE + login, lê a resposta e sonda se o servidor fechou a conexão.
pub(crate) fn trocar(endereco: &str, conta: &str, senha: &str) -> Resposta {
    trocar_e_manter(endereco, conta, senha).0
}

/// Como [`trocar`], mas devolve o soquete aberto para medir o que vem depois do `CNF`.
pub(crate) fn trocar_e_manter(endereco: &str, conta: &str, senha: &str) -> (Resposta, TcpStream) {
    let frame = frame_login(conta, senha);
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho da resposta");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo da resposta");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    // Sem FIN: `read` devolve timeout, não 0. A recusa mantém o soquete aberto para a janela de
    // erro do cliente; um `Ok(0)` aqui significaria FIN e a mensagem não seria desenhada.
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .expect("timeout de sonda");
    let mut sonda = [0u8; 1];
    let conexao_aberta = match stream.read(&mut sonda) {
        Ok(0) => false,
        Ok(_) => true,
        Err(_) => true,
    };
    (
        Resposta {
            conexao_aberta,
            opcode: u16::from_le_bytes([pacote[4], pacote[5]]),
            pacote,
        },
        stream,
    )
}
