//! Movimentação de itens do baú (`_MSG_TradingItem`/`CloseCargo`) em loopback.

use wyd_core::modelo::personagem::{BauDeConta, ItemBau};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::wire::opcode::Opcode;

use super::bau_suporte::{
    abrir_bau, enviar, frame_trading, inicial, item, ler_close_cargo, ler_send_item,
    ler_trading_item, npc_guarda, selecionar_com_guarda, GUARDA,
};
use super::repo::sem_quadro;
use super::suporte::selecionar;
use crate::porta::bau::LocalDeItem;

fn bau_com_item() -> BauDeConta {
    BauDeConta {
        coin: 0,
        itens: vec![ItemBau {
            slot: 7,
            item: item(1553),
        }],
    }
}

fn inicial_com_carry() -> wyd_core::modelo::personagem::PersonagemResumo {
    let mut p = inicial(500_000);
    p.carry[2] = item(591);
    p
}

#[test]
fn trading_item_troca_mochila_e_bau_e_responde_eco_e_dois_send_item() {
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        bau_com_item(),
        inicial_com_carry(),
    );
    selecionar_com_guarda(&mut a);

    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    let eco = ler_trading_item(&mut a);
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (2, 7, 1, 2)
    );
    assert_eq!(eco.warp_id, i32::from(GUARDA));
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (1, 2));
    assert_eq!(origem.item[..2], 1553i16.to_le_bytes());
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (2, 7));
    assert_eq!(destino.item[..2], 591i16.to_le_bytes());

    let movimentos = comercio.movimentos_bau();
    assert_eq!(movimentos.len(), 1);
    let mov = &movimentos[0];
    assert_eq!(mov.origem, LocalDeItem::Mochila { slot: 2 });
    assert_eq!(mov.destino, LocalDeItem::Bau { slot: 7 });
    assert_eq!(mov.origem_esperada, Some(item(591)));
    assert_eq!(mov.origem_resultante, Some(item(1553)));
    assert_eq!(mov.destino_esperado, Some(item(1553)));
    assert_eq!(mov.destino_resultante, Some(item(591)));
    let bau = comercio.carregar_bau().expect("bau");
    assert_eq!(bau.itens[0].slot, 7);
    assert_eq!(bau.itens[0].item, item(591));

    enviar(&mut a, &frame_trading(1, 2, 2, 7, i32::from(GUARDA)));
    let eco = ler_trading_item(&mut a);
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (1, 2, 2, 7)
    );
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (2, 7));
    assert_eq!(destino.item[..2], 1553i16.to_le_bytes());
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (1, 2));
    assert_eq!(origem.item[..2], 591i16.to_le_bytes());
    assert_eq!(comercio.movimentos_bau().len(), 2);
    let bau = comercio.carregar_bau().expect("bau");
    assert_eq!(bau.itens[0].item, item(1553));
    assert_eq!(
        comercio.leituras_do_bau(),
        (2, 0),
        "trocas com cargo leem só os itens do baú, sem ler moeda"
    );
    assert_eq!(
        comercio.slots_do_bau_lidos(),
        vec![7, 7],
        "cada troca lê só o slot envolvido do baú"
    );
    assert_eq!(
        comercio.leituras_bau_completas(),
        0,
        "TradingItem não lê o baú inteiro"
    );
    sem_quadro(&mut a, "troca de itens não envia quadro extra");
}

#[test]
fn trading_item_entre_slots_do_bau_le_apenas_origem_e_destino() {
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        bau_com_item(),
        inicial(0),
    );
    selecionar_com_guarda(&mut a);

    enviar(&mut a, &frame_trading(2, 9, 2, 7, i32::from(GUARDA)));
    let eco = ler_trading_item(&mut a);
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (2, 9, 2, 7)
    );
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (2, 7));
    assert_eq!(origem.item, [0u8; 8]);
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (2, 9));
    assert_eq!(destino.item[..2], 1553i16.to_le_bytes());

    let movimentos = comercio.movimentos_bau();
    assert_eq!(movimentos.len(), 1);
    let mov = &movimentos[0];
    assert_eq!(mov.origem, LocalDeItem::Bau { slot: 7 });
    assert_eq!(mov.destino, LocalDeItem::Bau { slot: 9 });
    assert_eq!(mov.origem_esperada, Some(item(1553)));
    assert_eq!(mov.origem_resultante, None);
    assert_eq!(mov.destino_esperado, None);
    assert_eq!(mov.destino_resultante, Some(item(1553)));
    assert_eq!(comercio.leituras_do_bau(), (2, 0));
    assert_eq!(comercio.slots_do_bau_lidos(), vec![7, 9]);
    assert_eq!(comercio.leituras_bau_completas(), 0);
    sem_quadro(&mut a, "troca bau/bau não envia quadro extra");
}

#[test]
fn trading_item_com_cargo_exige_guarda_na_vista_ou_skill_ht() {
    let (mut a, comercio) = abrir_bau(
        vec![
            npc_guarda(GUARDA, 2, (2300, 2100)),
            npc_guarda(1001, 1, (2116, 2110)),
        ],
        bau_com_item(),
        inicial_com_carry(),
    );
    selecionar(&mut a);
    super::suporte::ler_create_mob(&mut a, 1001, (2116, 2110), b"Bau");

    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    ler_close_cargo(&mut a);
    enviar(&mut a, &frame_trading(2, 7, 1, 2, 1001));
    ler_close_cargo(&mut a);
    enviar(&mut a, &frame_trading(2, 7, 1, 2, 12));
    ler_close_cargo(&mut a);
    assert!(comercio.movimentos_bau().is_empty());
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "recusa de acesso ao cargo não consulta o baú"
    );
    sem_quadro(&mut a, "recusas de cargo enviam só CloseCargo");
}

#[test]
fn trading_item_ht_com_skill_move_cargo_sem_guarda() {
    let mut p = inicial_com_carry();
    p.class = 3;
    p.learned_skill_mask = 0x2000;
    let (mut a, comercio) = abrir_bau(Vec::new(), bau_com_item(), p);
    selecionar(&mut a);

    enviar(&mut a, &frame_trading(2, 7, 1, 2, 0));
    let eco = ler_trading_item(&mut a);
    assert_eq!(eco.warp_id, 0);
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (1, 2));
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (2, 7));
    assert_eq!(comercio.movimentos_bau().len(), 1);
    assert_eq!(comercio.leituras_do_bau(), (1, 0));
    assert_eq!(comercio.slots_do_bau_lidos(), vec![7]);
    assert_eq!(comercio.leituras_bau_completas(), 0);
    sem_quadro(&mut a, "HT com skill não envia CloseCargo");
}

#[test]
fn trading_item_slots_invalidos_e_vazios_silenciam() {
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        bau_com_item(),
        inicial_com_carry(),
    );
    selecionar_com_guarda(&mut a);
    enviar(&mut a, &frame_trading(2, 128, 1, 2, i32::from(GUARDA)));
    enviar(&mut a, &frame_trading(1, 2, 1, 2, i32::from(GUARDA)));
    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    let _ = ler_trading_item(&mut a);
    let _ = ler_send_item(&mut a);
    let _ = ler_send_item(&mut a);
    assert_eq!(comercio.movimentos_bau().len(), 1);
    assert_eq!(
        comercio.leituras_do_bau(),
        (1, 0),
        "slot fora da faixa e mesmo slot não consultam o baú"
    );
    assert_eq!(comercio.slots_do_bau_lidos(), vec![7]);
    enviar(&mut a, &frame_trading(2, 9, 1, 5, i32::from(GUARDA)));
    enviar(&mut a, &frame_trading(1, 2, 2, 7, i32::from(GUARDA)));
    let _ = ler_trading_item(&mut a);
    let _ = ler_send_item(&mut a);
    let _ = ler_send_item(&mut a);
    assert_eq!(comercio.movimentos_bau().len(), 2);
    assert_eq!(
        comercio.leituras_do_bau(),
        (3, 0),
        "slots válidos leem o baú, inclusive para confirmar vazio"
    );
    assert_eq!(comercio.slots_do_bau_lidos(), vec![7, 9, 7]);
    assert_eq!(comercio.leituras_bau_completas(), 0);
    sem_quadro(&mut a, "pedidos inválidos não respondem");
}

#[test]
fn trading_item_falha_de_persistencia_silencia_e_preserva_slots() {
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        bau_com_item(),
        inicial_com_carry(),
    );
    selecionar_com_guarda(&mut a);
    comercio.falhar_item_uma_vez(StoreError::Unavailable { retryable: false });
    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    let eco = ler_trading_item(&mut a);
    assert_eq!((eco.dest_place, eco.src_place), (2, 1));
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (1, 2));
    assert_eq!(origem.item[..2], 1553i16.to_le_bytes());
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (2, 7));
    assert_eq!(destino.item[..2], 591i16.to_le_bytes());
    let movimentos = comercio.movimentos_bau();
    assert_eq!(movimentos.len(), 1);
    assert_eq!(movimentos[0].origem_esperada, Some(item(591)));
    sem_quadro(&mut a, "falha de persistência não responde");
}

#[test]
fn trading_item_equip_mochila_troca_sem_cargo_e_sem_guarda() {
    let mut p = inicial(0);
    p.equip[0] = item(31);
    p.carry[2] = item(591);
    let (mut a, comercio) = abrir_bau(Vec::new(), BauDeConta::default(), p);
    selecionar(&mut a);

    enviar(&mut a, &frame_trading(1, 2, 0, 0, 0));
    let eco = ler_trading_item(&mut a);
    assert_eq!((eco.dest_place, eco.src_place), (1, 0));
    let origem = ler_send_item(&mut a);
    assert_eq!((origem.inv_type, origem.slot), (0, 0));
    assert_eq!(origem.item[..2], 591i16.to_le_bytes());
    let destino = ler_send_item(&mut a);
    assert_eq!((destino.inv_type, destino.slot), (1, 2));
    assert_eq!(destino.item[..2], 31i16.to_le_bytes());
    let movimentos = comercio.movimentos_bau();
    assert_eq!(movimentos.len(), 1);
    assert_eq!(movimentos[0].origem, LocalDeItem::Equipamento { slot: 0 });
    assert_eq!(movimentos[0].destino, LocalDeItem::Mochila { slot: 2 });
    assert_eq!(movimentos[0].origem_esperada, Some(item(31)));
    assert_eq!(movimentos[0].destino_resultante, Some(item(31)));
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "troca sem cargo não consulta o baú"
    );
    assert_eq!(Opcode::TradingItem.wire(), 0x0376);
    sem_quadro(&mut a, "troca equip/mochila não envia quadro extra");
}
