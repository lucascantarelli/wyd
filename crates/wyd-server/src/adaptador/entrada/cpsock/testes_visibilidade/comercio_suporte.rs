//! Apoio comum dos testes CPSock de `Buy`/`Sell`: NPC, catálogo, frames e leitores.

use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Buy, MessagePanel, SendItem, UpdateEtc, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::repo::{servidor_com_dois_clientes_com_npcs_e_comercio, ComercioDeTeste};
use super::suporte::{abrir, selecionar};
use crate::dominio::comercio_npc::{CatalogoDeLoja, LinhaDeCatalogo};
use crate::dominio::npc::{ItemLoja, ItemNpc, NpcPronto, ScoreNpc};

pub(super) fn item(slot: u8, item_index: i16, quantity: u8, efeitos: [[u8; 2]; 3]) -> ItemLoja {
    ItemLoja {
        slot,
        item_index,
        efeitos,
        quantity,
    }
}

pub(super) fn vazio() -> [[u8; 2]; 3] {
    [[0, 0], [0, 0], [0, 0]]
}

pub(super) fn npc_com_loja(
    mob_id: u16,
    merchant: u8,
    pos: (i32, i32),
    loja: Vec<ItemLoja>,
) -> NpcPronto {
    NpcPronto {
        mob_id,
        npc_id: i32::from(mob_id),
        nome: String::from("Acessorios"),
        posicao: wyd_core::modelo::posicao::Ponto::novo(pos.0, pos.1),
        merchant,
        score: ScoreNpc {
            level: 2,
            ac: 3000,
            damage: 500,
            merchant,
            attack_run: 7,
            direction: 7,
            chaos_rate: 75,
            max_hp: 9000,
            max_mp: 0,
            hp: 9000,
            mp: 0,
            strength: 0,
            intelligence: 0,
            dexterity: 0,
            constitution: 1000,
        },
        equip: [59, 120, 121, 122, 123, 124, 0, 0, 0, 0, 0, 0, 4152, 0, 0, 0],
        grade: 0,
        template_name: String::from("Acessorios"),
        route_type: 0,
        generator_index: None,
        loja,
        exp_reward: 0,
        coin_reward: 0,
        carry: [crate::dominio::npc::ItemNpc::default(); 64],
    }
}

pub(super) fn mob_combatente() -> NpcPronto {
    let mut mob = npc_com_loja(1000, 0, (2117, 2100), Vec::new());
    mob.nome = String::from("Gremlin");
    mob.merchant = 0;
    mob.score = ScoreNpc {
        level: 1,
        ac: 0,
        damage: 0,
        merchant: 0,
        attack_run: 0,
        direction: 7,
        chaos_rate: 75,
        max_hp: 10,
        max_mp: 0,
        hp: 10,
        mp: 0,
        strength: 0,
        intelligence: 0,
        dexterity: 0,
        constitution: 0,
    };
    mob.exp_reward = 5_000;
    mob.coin_reward = 50;
    mob.carry[11] = ItemNpc {
        index: 591,
        effects: [[0, 0]; 3],
    };
    mob
}

pub(super) fn catalogo() -> Arc<CatalogoDeLoja> {
    Arc::new(
        CatalogoDeLoja::de_linhas(&[
            LinhaDeCatalogo {
                item_index: 591,
                base_price: 125_000,
                compra_override: None,
                venda_override: None,
                volatil: false,
                grade: 0,
            },
            LinhaDeCatalogo {
                item_index: 1553,
                base_price: 400,
                compra_override: None,
                venda_override: None,
                volatil: false,
                grade: 3,
            },
            LinhaDeCatalogo {
                item_index: 2000,
                base_price: 50_000,
                compra_override: Some(1_000),
                venda_override: Some(700),
                volatil: false,
                grade: 2,
            },
            LinhaDeCatalogo {
                item_index: 400,
                base_price: 400,
                compra_override: None,
                venda_override: None,
                volatil: true,
                grade: 0,
            },
        ])
        .expect("catálogo"),
    )
}

pub(super) fn inicial_com(moeda: i64) -> PersonagemResumo {
    let mut p = super::super::testes_selecao::personagem(3, "Aprendiz", 33);
    p.coin = moeda;
    p.pos_x = 2116;
    p.pos_y = 2100;
    p
}

pub(super) fn frame_buy(
    target_id: u16,
    target_inven_pos: i16,
    my_inven_pos: i16,
    coin: i32,
) -> Vec<u8> {
    let pedido = Buy {
        target_id,
        target_inven_pos,
        my_inven_pos,
        coin,
    };
    let mut frame = vec![0u8; Buy::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo Buy");
    Header {
        size: Buy::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Buy.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho Buy");
    encode_in_place(&mut frame, 0).expect("ofuscação Buy");
    frame
}

pub(super) fn ler_buy(stream: &mut TcpStream) -> Buy {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::Buy.wire());
    assert_eq!(pacote.len(), Buy::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    Buy::decode_checked(&pacote).expect("Buy")
}

pub(super) fn ler_etc(stream: &mut TcpStream) -> UpdateEtc {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 11);
    UpdateEtc::decode_checked(&pacote).expect("UpdateEtc")
}

pub(super) fn ler_send_item(stream: &mut TcpStream) -> SendItem {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::SendItem.wire());
    assert_eq!(pacote.len(), SendItem::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 11);
    SendItem::decode_checked(&pacote).expect("SendItem")
}

pub(super) fn ler_painel(stream: &mut TcpStream) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessagePanel.wire());
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 0);
    MessagePanel::decode_checked(&pacote)
        .expect("MessagePanel")
        .text_bytes()
        .to_vec()
}

pub(super) fn iniciar(
    npcs: Vec<NpcPronto>,
    inicial: PersonagemResumo,
) -> (TcpStream, Arc<ComercioDeTeste>) {
    let (bind, comercio) =
        servidor_com_dois_clientes_com_npcs_e_comercio(npcs, catalogo(), inicial);
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);
    stream.write_all(&[]).expect("stream pronto");
    (stream, comercio)
}

mod arch_quest;
mod quest;
