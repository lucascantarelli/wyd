//! Montagem das respostas da loja de NPC: `ShopList` e fala mínima do NPC.

use wyd_protocol::payload::{MessageChat, ShopList};

use super::conexao::Escritor;
use super::resposta::{responder_payload_com_tick, ID_CENA};
use super::Erro;
use crate::dominio::encodacao::preencher_nome_truncado;

/// `_MSG_ShopList` (`0x017C`) com `HEADER.ID = ESCENE_FIELD` (30000).
pub(super) fn responder_shop_list(
    escritor: &Escritor,
    key_word: u8,
    lista: &ShopList,
) -> Result<(), Erro> {
    responder_payload_com_tick(escritor, key_word, ID_CENA, 0, lista)
}

/// Fala mínima do NPC (`MessageChat` com `HEADER.ID` do mob, forma de `SendSay`).
pub(super) fn responder_fala_npc(
    escritor: &Escritor,
    key_word: u8,
    mob_id: u16,
    texto: &str,
) -> Result<(), Erro> {
    let mut fala = MessageChat { text: [0u8; 128] };
    preencher_nome_truncado(&mut fala.text, texto)
        .map_err(|erro| Erro::Frame(format!("CP1252: {erro}")))?;
    responder_payload_com_tick(escritor, key_word, mob_id, 0, &fala)
}
