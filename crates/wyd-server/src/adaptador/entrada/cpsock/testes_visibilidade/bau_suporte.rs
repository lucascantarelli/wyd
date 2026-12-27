//! Apoio dos testes CPSock de depósito/saque e do baú (`TradingItem`/`CloseCargo`).

use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

use wyd_core::modelo::personagem::{BauDeConta, ItemResumo, PersonagemResumo};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Deposit, TradingItem, UpdateCargoCoin, WirePayload, Withdraw};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::loja::npc_com_loja;
use super::repo::{servidor_com_dois_clientes_com_npcs_e_bau_e_personagem, ComercioDeTeste};
use super::suporte::{abrir, selecionar};
use crate::adaptador::entrada::cpsock::resposta_bau::OPCODE_CLOSE_CARGO;
use crate::dominio::npc::NpcPronto;

pub(super) use super::comercio_suporte::ler_send_item;

pub(super) const CLIENTE_ID: u16 = 11;
pub(super) const GUARDA: u16 = 1000;

pub(super) fn npc_guarda(mob_id: u16, merchant: u8, pos: (i32, i32)) -> NpcPronto {
    npc_com_loja(mob_id, "Bau", merchant, pos, Vec::new())
}

pub(super) fn inicial(moeda: i64) -> PersonagemResumo {
    let mut p = super::super::testes_selecao::personagem(3, "Aprendiz", 33);
    p.coin = moeda;
    p.pos_x = 2116;
    p.pos_y = 2100;
    p
}

pub(super) fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

pub(super) fn frame_parm(opcode: Opcode, coin: i32) -> Vec<u8> {
    let mut frame = match opcode {
        Opcode::Deposit => {
            let mut f = vec![0u8; Deposit::WIRE_LEN];
            Deposit { coin }.encode_into(&mut f).expect("corpo Deposit");
            f
        }
        Opcode::Withdraw => {
            let mut f = vec![0u8; Withdraw::WIRE_LEN];
            Withdraw { coin }
                .encode_into(&mut f)
                .expect("corpo Withdraw");
            f
        }
        _ => panic!("opcode de parm esperado"),
    };
    Header {
        size: frame.len() as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn frame_trading(
    dest_place: u8,
    dest_slot: u8,
    src_place: u8,
    src_slot: u8,
    warp_id: i32,
) -> Vec<u8> {
    let pedido = TradingItem {
        dest_place,
        dest_slot,
        src_place,
        src_slot,
        warp_id,
    };
    let mut frame = vec![0u8; TradingItem::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo TradingItem");
    Header {
        size: TradingItem::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::TradingItem.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho TradingItem");
    encode_in_place(&mut frame, 0).expect("ofuscação TradingItem");
    frame
}

pub(super) fn ler_deposito(stream: &mut TcpStream) -> i32 {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::Deposit.wire());
    assert_eq!(pacote.len(), Deposit::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    Deposit::decode_checked(&pacote).expect("Deposit").coin
}

pub(super) fn ler_saque(stream: &mut TcpStream) -> i32 {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::Withdraw.wire());
    assert_eq!(pacote.len(), Withdraw::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    Withdraw::decode_checked(&pacote).expect("Withdraw").coin
}

pub(super) fn ler_cargo_coin(stream: &mut TcpStream) -> i32 {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateCargoCoin.wire());
    assert_eq!(pacote.len(), UpdateCargoCoin::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, CLIENTE_ID);
    UpdateCargoCoin::decode_checked(&pacote)
        .expect("UpdateCargoCoin")
        .coin
}

pub(super) fn ler_trading_item(stream: &mut TcpStream) -> TradingItem {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::TradingItem.wire());
    assert_eq!(pacote.len(), TradingItem::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, CLIENTE_ID);
    TradingItem::decode_checked(&pacote).expect("TradingItem")
}

pub(super) fn ler_close_cargo(stream: &mut TcpStream) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, OPCODE_CLOSE_CARGO);
    assert_eq!(pacote.len(), HEADER_SIZE);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho CloseCargo");
    assert_eq!(cabecalho.message_type, OPCODE_CLOSE_CARGO);
    assert_eq!(cabecalho.id, 30000);
}

pub(super) fn abrir_bau(
    npcs: Vec<NpcPronto>,
    bau: BauDeConta,
    inicial: PersonagemResumo,
) -> (TcpStream, Arc<ComercioDeTeste>) {
    let (bind, comercio) =
        servidor_com_dois_clientes_com_npcs_e_bau_e_personagem(npcs, bau, inicial);
    let stream = abrir(&bind, "teste01");
    (stream, comercio)
}

pub(super) fn selecionar_com_guarda(stream: &mut TcpStream) {
    selecionar(stream);
    super::suporte::ler_create_mob(stream, GUARDA, (2116, 2110), b"Bau");
}

pub(super) fn enviar(stream: &mut TcpStream, frame: &[u8]) {
    stream.write_all(frame).expect("enviar frame");
}
