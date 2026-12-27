//! Bordas de `ShopList` e abertura do baú da conta (`merchant=2`).

use std::io::Write;
use std::net::TcpStream;

use wyd_core::modelo::personagem::{BauDeConta, ItemBau, ItemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{UpdateCargoCoin, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::comercio_suporte::{frame_buy, inicial_com, iniciar, ler_painel, ler_send_item};
use super::comercio_venda::frame_sell;
use super::loja::{frame_req_shop_list, item, ler_fala, ler_lista, npc_com_loja, vazio, wire_item};
use super::repo::{
    sem_quadro, servidor_com_dois_clientes_com_npcs, servidor_com_dois_clientes_com_npcs_e_bau,
};
use super::suporte::{abrir, ler_create_mob, selecionar};

fn ler_cargo_coin(stream: &mut TcpStream) -> i32 {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateCargoCoin.wire());
    assert_eq!(pacote.len(), UpdateCargoCoin::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 11);
    UpdateCargoCoin::decode_checked(&pacote)
        .expect("UpdateCargoCoin")
        .coin
}

#[test]
fn shop_list_sem_itens_envia_os_27_slots_zerados() {
    let bind = servidor_com_dois_clientes_com_npcs(vec![npc_com_loja(
        1000,
        "Acessorios",
        1,
        (2116, 2110),
        Vec::new(),
    )]);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");

    a.write_all(&frame_req_shop_list(1000, 43))
        .expect("ReqShopList sem itens");
    assert_eq!(ler_fala(&mut a, 1000), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(lista.shop_type, 1);
    assert_eq!(lista.tax, 0);
    assert!(
        lista.items.iter().all(|slot| *slot == [0u8; 8]),
        "loja sem itens deve ter os 27 slots zerados"
    );
    sem_quadro(&mut a, "loja sem itens não envia quadro extra");
}

#[test]
fn shop_list_quantity_com_tres_efeitos_ocupados_nao_acrescenta_ef_amount() {
    let efeitos = [[43, 4], [10, 7], [30, 9]];
    let loja = vec![item(4, 591, 7, efeitos)];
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

    a.write_all(&frame_req_shop_list(1000, 44))
        .expect("ReqShopList três efeitos");
    assert_eq!(ler_fala(&mut a, 1000), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(
        lista.items[4],
        wire_item(591, efeitos),
        "sem par livre, os três efeitos ficam intactos e sem EF_AMOUNT"
    );
    sem_quadro(&mut a, "loja com efeitos ocupados não envia quadro extra");
}

#[test]
fn shop_list_item_256_serializa_indice_em_dois_bytes() {
    let loja = vec![item(0, 256, 1, vazio())];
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

    a.write_all(&frame_req_shop_list(1000, 45))
        .expect("ReqShopList índice 256");
    assert_eq!(ler_fala(&mut a, 1000), b"Bem-vindo \xe0 minha loja!");
    let lista = ler_lista(&mut a);
    assert_eq!(lista.items[0], [0x00, 0x01, 0, 0, 0, 0, 0, 0]);
    assert_eq!(lista.items[0], wire_item(256, vazio()));
    sem_quadro(&mut a, "loja com índice 256 não envia quadro extra");
}

#[test]
fn req_shop_list_merchant_2_abre_bau_com_moeda_e_itens_em_ordem() {
    let bau = BauDeConta {
        coin: 987_654,
        itens: vec![
            ItemBau {
                slot: 37,
                item: ItemResumo {
                    index: 591,
                    qty: 2,
                    refine: 4,
                    ..ItemResumo::VAZIO
                },
            },
            ItemBau {
                slot: 0,
                item: ItemResumo {
                    index: 2000,
                    qty: 5,
                    ..ItemResumo::VAZIO
                },
            },
        ],
    };
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_bau(
        vec![npc_com_loja(1000, "Bau", 2, (2116, 2110), Vec::new())],
        bau,
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Bau");

    a.write_all(&frame_req_shop_list(1000, 71))
        .expect("ReqShopList baú");
    assert_eq!(ler_cargo_coin(&mut a), 987_654);
    let slot0 = ler_send_item(&mut a);
    assert_eq!((slot0.inv_type, slot0.slot), (2, 0));
    assert_eq!(slot0.item, wire_item(2000, [[61, 5], [0, 0], [0, 0]]));
    let slot37 = ler_send_item(&mut a);
    assert_eq!((slot37.inv_type, slot37.slot), (2, 37));
    assert_eq!(slot37.item, wire_item(591, [[61, 2], [43, 4], [0, 0]]));
    assert_eq!(
        comercio.leituras_bau_completas(),
        1,
        "abertura lê moeda e itens em uma única chamada"
    );
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "abertura não usa leituras separadas de moeda e itens"
    );
    sem_quadro(&mut a, "baú não envia ShopList nem fala");
}

#[test]
fn req_shop_list_merchant_2_bau_vazio_envia_apenas_moeda() {
    let (bind, _comercio) = servidor_com_dois_clientes_com_npcs_e_bau(
        vec![npc_com_loja(1000, "Bau", 2, (2116, 2110), Vec::new())],
        BauDeConta::default(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Bau");

    a.write_all(&frame_req_shop_list(1000, 72))
        .expect("ReqShopList baú vazio");
    assert_eq!(ler_cargo_coin(&mut a), 0);
    sem_quadro(&mut a, "baú vazio envia só UpdateCargoCoin");
}

#[test]
fn req_shop_list_merchant_2_fora_da_vista_e_falha_silenciam() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_bau(
        vec![
            npc_com_loja(1000, "Bau longe", 2, (2300, 2100), Vec::new()),
            npc_com_loja(1001, "Bau perto", 2, (2116, 2110), Vec::new()),
        ],
        BauDeConta {
            coin: 77,
            itens: Vec::new(),
        },
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1001, (2116, 2110), b"Bau perto");

    a.write_all(&frame_req_shop_list(1000, 73))
        .expect("ReqShopList baú longe");
    comercio.falhar_bau_uma_vez(StoreError::Unavailable { retryable: false });
    a.write_all(&frame_req_shop_list(1001, 74))
        .expect("ReqShopList baú com falha");
    a.write_all(&frame_req_shop_list(1001, 75))
        .expect("ReqShopList baú recuperado");
    assert_eq!(ler_cargo_coin(&mut a), 77);
    sem_quadro(
        &mut a,
        "baú fora da vista e falha de persistência não respondem",
    );
}

#[test]
fn buy_e_sell_com_merchant_2_recusam_com_painel_sem_persistir() {
    let npc = npc_com_loja(1000, "Bau", 2, (2116, 2110), Vec::new());
    let mut inicial = inicial_com(500_000);
    inicial.carry[3] = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Bau");

    a.write_all(&frame_buy(1000, 0, 3, 1))
        .expect("Buy merchant 2");
    assert_eq!(
        ler_painel(&mut a),
        b"Pode comprar itens apenas do mercador."
    );
    a.write_all(&frame_sell(1000, 1, 3))
        .expect("Sell merchant 2");
    assert_eq!(
        ler_painel(&mut a),
        b"Poss\xedvel vender somente para comerciantes."
    );
    assert!(
        comercio.registros().is_empty(),
        "merchant=2 não persiste troca"
    );
    sem_quadro(
        &mut a,
        "Buy/Sell com merchant=2 não respondem além do painel",
    );
}
