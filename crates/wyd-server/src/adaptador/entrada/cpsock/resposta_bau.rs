//! Respostas do baú da conta (`merchant=2`): `UpdateCargoCoin` e `SendItem` do baú.
//!
//! `H` até a captura 7662: `UpdateCargoCoin` (57 B, moeda em `@12`) e `SendItem` com
//! `inv_type = ITEM_PLACE_CARGO (2)` seguem o OpenWYD/`openCargo`; o `HEADER.ID` da
//! moeda é o `client_id` da conexão.

use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::UpdateCargoCoin;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};

use super::conexao::Escritor;
use super::item_wire::item_bytes_de_bau;
use super::resposta::{responder_payload_com_tick, ID_CENA};
use super::resposta_comercio::{i32_de_i64, responder_send_item};
use super::Erro;

/// Sinal S→C `CloseCargo` (`412`, `ESCENE_FIELD`): `MSG_STANDARD` header-only 12 B.
///
/// No C++ `_MSG_TradingItem.cpp:51,57,68` a recusa usa
/// `SendClientSignal(conn, ESCENE_FIELD, 412)`, ou seja `Type = 0x019C` e `ID = 30000`.
/// `H` até a captura 7662; `CloseCargo` não está no catálogo congelado de `Basedef.h`.
pub(super) const OPCODE_CLOSE_CARGO: u16 = 0x019C;

/// `InvType` do baú da conta (`ITEM_PLACE_CARGO`) no `SendItem`.
const INV_TYPE_BAU: u16 = 2;

/// `_MSG_UpdateCargoCoin` (`0x0339`, 57 B) com `HEADER.ID = client_id` e moeda saturada.
pub(super) fn responder_update_cargo_coin(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    coin: i64,
) -> Result<(), Erro> {
    responder_payload_com_tick(
        escritor,
        key_word,
        client_id,
        0,
        &UpdateCargoCoin {
            coin: i32_de_i64(coin),
        },
    )
}

/// `_MSG_SendItem` de um slot ocupado do baú (`inv_type=2`) com o item de 8 B.
pub(super) fn responder_send_item_bau(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    slot: u8,
    item: ItemResumo,
) -> Result<(), Erro> {
    responder_send_item(
        escritor,
        key_word,
        client_id,
        INV_TYPE_BAU,
        u16::from(slot),
        item_bytes_de_bau(item),
    )
}

/// Sinal header-only `CloseCargo` (`0x019C`) com `HEADER.ID = ESCENE_FIELD`.
pub(super) fn responder_close_cargo(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    let mut frame = vec![0u8; HEADER_SIZE];
    Header {
        size: HEADER_SIZE as u16,
        key_word,
        checksum: 0,
        message_type: OPCODE_CLOSE_CARGO,
        id: ID_CENA,
        client_tick: 0,
    }
    .encode(&mut frame)
    .map_err(|e| Erro::Frame(e.to_string()))?;
    encode_in_place(&mut frame, key_word).map_err(|e| Erro::Frame(e.to_string()))?;
    escritor.escrever(&frame)
}
