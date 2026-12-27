//! Respostas do comércio de NPC: eco `Buy`/`Sell`, `SendItem`, `UpdateEtc` e `CloseShop`.
//!
//! `H` até a captura 7662: ordem de envio e `HEADER.ID` seguem o C++/Go de
//! referência (`ID = 30000` no eco e no `CloseShop`; `client_id` no `SendItem`
//! e no `UpdateEtc`).

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::{Buy, Sell, SendItem, UpdateEtc};
use wyd_protocol::wire::opcode::Opcode;

use super::conexao::Escritor;
use super::item_wire::item_bytes;
use super::resposta::{self, responder_payload_com_tick, ID_CENA};
use super::Erro;

pub(super) fn i32_de_i64(valor: i64) -> i32 {
    i32::try_from(valor).unwrap_or(if valor < 0 { i32::MIN } else { i32::MAX })
}

/// Eco de `_MSG_Buy` com o saldo novo e `HEADER.ID = ESCENE_FIELD`.
pub(super) fn responder_buy_eco(
    escritor: &Escritor,
    key_word: u8,
    pedido: &Buy,
    coin: i64,
) -> Result<(), Erro> {
    let eco = Buy {
        coin: i32_de_i64(coin),
        ..*pedido
    };
    responder_payload_com_tick(escritor, key_word, ID_CENA, 0, &eco)
}

/// Eco de `_MSG_Sell` com o corpo original e `HEADER.ID = ESCENE_FIELD`.
pub(super) fn responder_sell_eco(
    escritor: &Escritor,
    key_word: u8,
    pedido: &Sell,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_CENA, 0, pedido)
}

/// `_MSG_CloseShop` header-only com `HEADER.ID = ESCENE_FIELD`.
pub(super) fn responder_close_shop(escritor: &Escritor, key_word: u8) -> Result<(), Erro> {
    resposta::responder(escritor, key_word, Opcode::CloseShop, ID_CENA, &[])
}

/// `_MSG_SendItem` com `HEADER.ID = client_id` e o item de 8 B do slot.
pub(super) fn responder_send_item(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    inv_type: u16,
    slot: u16,
    item: [u8; 8],
) -> Result<(), Erro> {
    let pacote = SendItem {
        inv_type,
        slot,
        item,
    };
    responder_payload_com_tick(escritor, key_word, client_id, 0, &pacote)
}

/// `_MSG_SendItem` de slot de mochila a partir do resumo (16 + `pos` no banco).
pub(super) fn responder_send_item_carry(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    my_inven_pos: i16,
    item: wyd_core::modelo::personagem::ItemResumo,
    classe: i16,
) -> Result<(), Erro> {
    let slot_banco = 16 + usize::try_from(my_inven_pos).unwrap_or(0);
    responder_send_item(
        escritor,
        key_word,
        client_id,
        1,
        my_inven_pos as u16,
        item_bytes(item, slot_banco, classe),
    )
}

/// `_MSG_UpdateEtc` de 48 B com o estado atual do personagem e `HEADER.ID = client_id`.
pub(super) fn responder_update_etc(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    personagem: &PersonagemResumo,
) -> Result<(), Erro> {
    let etc = UpdateEtc {
        hold: 0,
        exp: personagem.exp,
        learn: personagem.learned_skill_mask,
        score_bonus: u16::try_from(personagem.score_bonus).unwrap_or(0),
        special_bonus: u16::try_from(personagem.special_bonus).unwrap_or(0),
        skill_bonus: u16::try_from(personagem.skill_bonus).unwrap_or(0),
        magic: u16::try_from(personagem.magic).unwrap_or(0),
        coin: i32_de_i64(personagem.coin),
    };
    responder_payload_com_tick(escritor, key_word, client_id, 0, &etc)
}
