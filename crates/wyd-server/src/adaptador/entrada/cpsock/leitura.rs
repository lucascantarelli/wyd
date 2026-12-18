//! Leitura de um frame do CPSock e conferência de ofuscação/checksum (`N4`).
//!
//! O socket e os prazos vêm da fachada `ConexaoDeRede` do `wyd-net`; aqui ficam só o
//! enquadramento, a ofuscação e o checksum do `wyd-protocol`.

use wyd_net::adaptador::tokio::ConexaoDeRede;
use wyd_protocol::codec::checksum::{self, ChecksumPolicy};
use wyd_protocol::codec::ofuscacao::decode_in_place;
use wyd_protocol::wire::header::{Header, HEADER_SIZE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::Erro;

/// Frame já em claro: cabeçalho decodificado e corpo desofuscado.
#[derive(Debug, Clone)]
pub(super) struct Pedido {
    /// `KeyWord` do frame de entrada — a resposta reusa a mesma chave.
    pub key_word: u8,
    /// `Type` do pacote (`Opcode::wire()`), lido do cabeçalho já desofuscado.
    pub opcode: Option<Opcode>,
    /// Pacote inteiro em claro, `HEADER` incluso.
    pub pacote: Vec<u8>,
    /// `ClientTick` declarado no cabeçalho do pedido.
    pub client_tick: u32,
}

/// Lê um frame inteiro e devolve o pacote em claro.
///
/// O `Size` vem do `HEADER` (sempre claro) e o resto é lido antes de desofuscar; o checksum
/// aditivo é conferido em política estrita, como no canal legado.
pub(super) fn ler_frame(conexao: &mut ConexaoDeRede) -> Result<Pedido, Erro> {
    let mut head = [0u8; HEADER_SIZE];
    conexao.ler_exato(&mut head)?;
    // Só `Size` (0..2), `KeyWord` (2) e `CheckSum` (3) chegam em claro: a ofuscação começa no
    // deslocamento 4 (`KEYWORD_OFFSET`), então `Type`/`ID`/`ClientTick` só valem depois de
    // `decode_in_place`.
    let tamanho = usize::from(u16::from_le_bytes([head[0], head[1]]));
    if !(MIN_MESSAGE_SIZE..=MAX_MESSAGE_SIZE).contains(&tamanho) {
        return Err(Erro::Frame(format!("Size {tamanho} fora da faixa")));
    }
    let mut pacote = vec![0u8; tamanho];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    conexao.ler_exato(&mut pacote[HEADER_SIZE..])?;
    let calculado = decode_in_place(&mut pacote).map_err(|e| Erro::Frame(e.to_string()))?;
    checksum::verify(calculado, pacote[3], ChecksumPolicy::Strict)
        .map_err(|e| Erro::Frame(e.to_string()))?;
    let cabecalho = Header::decode(&pacote).map_err(|e| Erro::Frame(e.to_string()))?;
    Ok(Pedido {
        key_word: cabecalho.key_word,
        opcode: Opcode::from_wire(cabecalho.message_type),
        pacote,
        client_tick: cabecalho.client_tick,
    })
}
