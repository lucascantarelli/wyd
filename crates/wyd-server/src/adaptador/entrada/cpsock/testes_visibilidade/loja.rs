//! Loja de NPC (`_MSG_REQShopList` → fala/`ShopList`) em loopback no CPSock.

use std::io::Write;
use std::net::TcpStream;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{MessageChat, MessagePanel, ReqShopList, ShopList, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::repo::{sem_quadro, servidor_com_dois_clientes_com_npcs};
use super::suporte::{abrir, ler_create_mob, selecionar};
use crate::dominio::basemob::EF_AMOUNT;
use crate::dominio::npc::{ItemLoja, NpcPronto, ScoreNpc};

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
    nome: &str,
    merchant: u8,
    pos: (i32, i32),
    loja: Vec<ItemLoja>,
) -> NpcPronto {
    NpcPronto {
        mob_id,
        npc_id: i32::from(mob_id),
        nome: nome.to_string(),
        posicao: Ponto::novo(pos.0, pos.1),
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

pub(super) fn frame_req_shop_list(target: u16, tick: u32) -> Vec<u8> {
    let pedido = ReqShopList { target, unk: 0 };
    let mut frame = vec![0u8; ReqShopList::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo ReqShopList");
    Header {
        size: ReqShopList::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::REQShopList.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ReqShopList");
    encode_in_place(&mut frame, 0).expect("ofuscação ReqShopList");
    frame
}

pub(super) fn ler_fala(stream: &mut TcpStream, id: u16) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessageChat.wire());
    assert_eq!(pacote.len(), MessageChat::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, id);
    MessageChat::decode_checked(&pacote)
        .expect("MessageChat")
        .text_bytes()
        .to_vec()
}

pub(super) fn ler_lista(stream: &mut TcpStream) -> ShopList {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::ShopList.wire());
    assert_eq!(pacote.len(), ShopList::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    ShopList::decode_checked(&pacote).expect("ShopList")
}

fn ler_painel(stream: &mut TcpStream) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessagePanel.wire());
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 0);
    MessagePanel::decode_checked(&pacote)
        .expect("MessagePanel")
        .text_bytes()
        .to_vec()
}

pub(super) fn wire_item(indice: i16, pares: [[u8; 2]; 3]) -> [u8; 8] {
    let mut wire = [0u8; 8];
    wire[..2].copy_from_slice(&indice.to_le_bytes());
    for (slot, par) in pares.iter().enumerate() {
        wire[2 + slot * 2..4 + slot * 2].copy_from_slice(par);
    }
    wire
}

#[test]
fn req_shop_list_abre_loja_comum_com_saudacao_e_itens() {
    let loja = vec![
        item(20, 4131, 1, [[43, 4], [0, 0], [0, 0]]),
        item(0, 3322, 10, vazio()),
        item(26, 591, 1, vazio()),
    ];
    let bind = servidor_com_dois_clientes_com_npcs(vec![npc_com_loja(
        1000,
        "Acessorios",
        1,
        (2116, 2110),
        loja,
    )]);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");

    a.write_all(&frame_req_shop_list(1000, 41))
        .expect("ReqShopList");
    assert_eq!(ler_fala(&mut a, 1000), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(lista.shop_type, 1);
    assert_eq!(lista.tax, 0);
    assert_eq!(
        lista.items[0],
        wire_item(3322, [[EF_AMOUNT, 10], [0, 0], [0, 0]])
    );
    assert_eq!(lista.items[20], wire_item(4131, [[43, 4], [0, 0], [0, 0]]));
    assert_eq!(lista.items[26], wire_item(591, vazio()));
    for (indice, item) in lista.items.iter().enumerate() {
        if ![0, 20, 26].contains(&indice) {
            assert_eq!(*item, [0u8; 8], "slot {indice} vazio");
        }
    }
    sem_quadro(&mut a, "loja não envia quadro extra");
}

#[test]
fn req_shop_list_de_loja_especial_usa_shop_type_3() {
    let bind = servidor_com_dois_clientes_com_npcs(vec![npc_com_loja(
        1001,
        "Mestre Archi",
        19,
        (2116, 2110),
        vec![item(9, 633, 1, vazio())],
    )]);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1001, (2116, 2110), b"Mestre Archi");

    a.write_all(&frame_req_shop_list(1001, 42))
        .expect("ReqShopList");
    assert_eq!(ler_fala(&mut a, 1001), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(lista.shop_type, 3);
    assert_eq!(lista.tax, 0);
    assert_eq!(lista.items[9], wire_item(633, vazio()));
    assert_eq!(lista.items[0], [0u8; 8]);
    sem_quadro(&mut a, "loja especial não envia quadro extra");
}

#[test]
fn req_shop_list_de_nao_mercante_envia_painel_mesmo_fora_da_vista() {
    let bind = servidor_com_dois_clientes_com_npcs(vec![npc_com_loja(
        1000,
        "Orc Penado",
        0,
        (2300, 2100),
        Vec::new(),
    )]);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);

    a.write_all(&frame_req_shop_list(1000, 51))
        .expect("ReqShopList NPC comum");
    assert_eq!(ler_painel(&mut a), b"Este NPC n\xe3o \xe9 um mercante.");
    a.write_all(&frame_req_shop_list(1999, 52))
        .expect("ReqShopList alvo sem NPC");
    assert_eq!(ler_painel(&mut a), b"Este NPC n\xe3o \xe9 um mercante.");
    sem_quadro(&mut a, "painel de não mercante não deixa quadro extra");
}

#[test]
fn req_shop_list_ignora_alvo_fora_da_faixa_fora_da_vista_e_sem_loja() {
    let bind = servidor_com_dois_clientes_com_npcs(vec![
        npc_com_loja(1000, "Treinador", 36, (2118, 2110), Vec::new()),
        npc_com_loja(
            1001,
            "Longe",
            1,
            (2140, 2100),
            vec![item(0, 591, 1, vazio())],
        ),
        npc_com_loja(
            1002,
            "Acessorios",
            1,
            (2116, 2110),
            vec![item(0, 633, 1, vazio())],
        ),
    ]);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2118, 2110), b"Treinador");
    ler_create_mob(&mut a, 1002, (2116, 2110), b"Acessorios");

    a.write_all(&frame_req_shop_list(12, 61))
        .expect("ReqShopList jogador");
    a.write_all(&frame_req_shop_list(1000, 62))
        .expect("ReqShopList merchant 36");
    a.write_all(&frame_req_shop_list(1001, 63))
        .expect("ReqShopList fora da vista");
    a.write_all(&frame_req_shop_list(1002, 64))
        .expect("ReqShopList válido");
    assert_eq!(ler_fala(&mut a, 1002), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(lista.shop_type, 1);
    assert_eq!(lista.items[0], wire_item(633, vazio()));
    sem_quadro(&mut a, "pedidos ignorados não respondem");
}

#[test]
fn req_shop_list_antes_da_selecao_nao_responde_e_sessao_continua() {
    let bind = servidor_com_dois_clientes_com_npcs(vec![npc_com_loja(
        1000,
        "Acessorios",
        1,
        (2116, 2110),
        vec![item(0, 591, 1, vazio())],
    )]);
    let mut a = abrir(&bind, "teste01");
    a.write_all(&frame_req_shop_list(1000, 31))
        .expect("ReqShopList antes da seleção");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");

    a.write_all(&frame_req_shop_list(1000, 32))
        .expect("ReqShopList após seleção");
    assert_eq!(ler_fala(&mut a, 1000), b"Bem-vindo \xe0 minha loja!");
    assert_eq!(ler_lista(&mut a).items[0], wire_item(591, vazio()));
    sem_quadro(&mut a, "pedido antes da seleção não deixou resposta");
}
