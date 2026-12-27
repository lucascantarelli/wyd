//! `_MSG_Sell` em loopback no CPSock: fórmula, slots, painéis e persistência.

use std::io::Write;
use std::net::TcpStream;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Sell, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::comercio_suporte::{
    inicial_com, iniciar, item, ler_etc, ler_painel, ler_send_item, npc_com_loja, vazio,
};
use super::repo::sem_quadro;
use super::suporte::ler_create_mob;

pub(super) fn frame_sell(target_id: u16, my_type: i16, my_pos: i16) -> Vec<u8> {
    let pedido = Sell {
        target_id,
        my_type,
        my_pos,
    };
    let mut frame = vec![0u8; Sell::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo Sell");
    Header {
        size: Sell::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Sell.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho Sell");
    encode_in_place(&mut frame, 0).expect("ofuscação Sell");
    frame
}

fn ler_sell(stream: &mut TcpStream) -> Sell {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::Sell.wire());
    assert_eq!(pacote.len(), Sell::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    Sell::decode_checked(&pacote).expect("Sell")
}

fn com_carry(mut p: PersonagemResumo, pos: usize, item: ItemResumo) -> PersonagemResumo {
    p.carry[pos] = item;
    p
}

#[test]
fn sell_carry_credita_formula_limpa_slot_e_persiste() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let inicial = com_carry(
        inicial_com(1_000),
        3,
        ItemResumo {
            index: 591,
            qty: 1,
            refine: 4,
            ..ItemResumo::VAZIO
        },
    );
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_sell(1000, 1, 3)).expect("Sell");
    let eco = ler_sell(&mut a);
    assert_eq!((eco.target_id, eco.my_type, eco.my_pos), (1000, 1, 3));
    let send = ler_send_item(&mut a);
    assert_eq!((send.inv_type, send.slot), (1, 3));
    assert_eq!(send.item, [0u8; 8]);
    assert_eq!(ler_etc(&mut a).coin, 16_625);
    let registros = comercio.registros();
    assert_eq!(registros.len(), 1);
    let troca = &registros[0];
    assert_eq!(
        (troca.moeda_esperada, troca.moeda_resultante),
        (1_000, 16_625)
    );
    assert_eq!(troca.slot, 19);
    assert_eq!(troca.item_esperado.map(|i| i.index), Some(591));
    assert_eq!(troca.item_resultante, None);
    a.write_all(&frame_sell(1000, 1, 3)).expect("Sell repetido");
    sem_quadro(&mut a, "slot limpo recusa silenciosamente");
}

#[test]
fn sell_equipamento_limpa_slot_1_e_credita_venda() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(1_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_sell(1000, 0, 1)).expect("Sell equip");
    assert_eq!(ler_sell(&mut a).my_type, 0);
    let send = ler_send_item(&mut a);
    assert_eq!((send.inv_type, send.slot), (0, 1));
    assert_eq!(send.item, [0u8; 8]);
    assert_eq!(ler_etc(&mut a).coin, 1_100);
    let registros = comercio.registros();
    assert_eq!(registros.len(), 1);
    assert_eq!(registros[0].slot, 1);
    assert_eq!(registros[0].item_esperado.map(|i| i.index), Some(1553));
    sem_quadro(
        &mut a,
        "venda de equipamento não envia UpdateEquip nesta frente",
    );
}

#[test]
fn sell_pocao_poe_painel_e_nao_persiste() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 400, 1, vazio())]);
    let inicial = com_carry(
        inicial_com(1_000),
        2,
        ItemResumo {
            index: 400,
            qty: 1,
            ..ItemResumo::VAZIO
        },
    );
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_sell(1000, 1, 2)).expect("Sell poção");
    assert_eq!(
        ler_painel(&mut a),
        b"Po\xe7\xf5es n\xe3o podem ser vendidas."
    );
    assert!(comercio.registros().is_empty());
    sem_quadro(&mut a, "poção volátil não responde além do painel");
}

#[test]
fn sell_merchant_19_envia_painel_e_loja_distante_fecha_loja() {
    let perto = npc_com_loja(1000, 19, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let longe = npc_com_loja(1001, 1, (2140, 2100), vec![item(0, 591, 1, vazio())]);
    let inicial = com_carry(
        inicial_com(1_000),
        3,
        ItemResumo {
            index: 591,
            qty: 1,
            ..ItemResumo::VAZIO
        },
    );
    let (mut a, comercio) = iniciar(vec![perto, longe], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_sell(1000, 1, 3)).expect("Sell 19");
    assert_eq!(
        ler_painel(&mut a),
        b"Poss\xedvel vender somente para comerciantes."
    );
    a.write_all(&frame_sell(1001, 1, 3)).expect("Sell longe");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CloseShop.wire());
    assert_eq!(pacote.len(), 12);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    assert!(comercio.registros().is_empty());
    sem_quadro(&mut a, "painel/CloseShop de venda não persistem");
}

#[test]
fn sell_item_proibido_vazio_tipo_invalido_e_fora_do_catalogo_silenciam() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let mut inicial = inicial_com(1_000);
    inicial.carry[0] = ItemResumo {
        index: 3193,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    inicial.carry[1] = ItemResumo {
        index: 999,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    inicial.carry[3] = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    for frame in [
        frame_sell(1000, 1, 0),
        frame_sell(1000, 1, 1),
        frame_sell(1000, 1, 2),
        frame_sell(1000, 0, 0),
        frame_sell(1000, 1, 60),
        frame_sell(1000, 2, 0),
        frame_sell(999, 1, 3),
    ] {
        a.write_all(&frame).expect("Sell silencioso");
    }
    sem_quadro(&mut a, "recusas silenciosas de venda não respondem");
    assert!(comercio.registros().is_empty());
}

#[test]
fn sell_falha_de_persistencia_mantem_item_e_saldo() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let inicial = com_carry(
        inicial_com(1_000),
        3,
        ItemResumo {
            index: 591,
            qty: 1,
            ..ItemResumo::VAZIO
        },
    );
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    comercio.falhar_uma_vez(StoreError::VersionConflict);
    a.write_all(&frame_sell(1000, 1, 3)).expect("Sell falho");
    a.write_all(&frame_sell(1000, 1, 3)).expect("Sell válido");
    assert_eq!(ler_sell(&mut a).my_pos, 3);
    assert_eq!(ler_send_item(&mut a).item, [0u8; 8]);
    assert_eq!(ler_etc(&mut a).coin, 16_625);
    assert_eq!(
        comercio.registros().len(),
        1,
        "só a segunda venda persistiu"
    );
    assert_eq!(
        comercio.registros()[0].moeda_esperada,
        1_000,
        "saldo original preservado"
    );
    sem_quadro(&mut a, "falha de persistência não responde");
}

#[test]
fn sell_repetido_silencia_sem_novo_credito() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let inicial = com_carry(
        inicial_com(1_000),
        3,
        ItemResumo {
            index: 591,
            qty: 1,
            ..ItemResumo::VAZIO
        },
    );
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    let frame = frame_sell(1000, 1, 3);
    a.write_all(&frame).expect("Sell");
    assert_eq!(ler_sell(&mut a).my_pos, 3);
    assert_eq!(ler_send_item(&mut a).item, [0u8; 8]);
    assert_eq!(ler_etc(&mut a).coin, 16_625);

    a.write_all(&frame).expect("Sell repetido");
    sem_quadro(&mut a, "venda repetida não responde nem credita de novo");
    assert_eq!(comercio.registros().len(), 1);
}
