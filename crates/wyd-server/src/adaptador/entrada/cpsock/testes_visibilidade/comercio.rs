//! `_MSG_Buy` em loopback no CPSock: preço, saldo, slot, painéis e persistência.

use std::io::Write;

use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::comercio_suporte::{
    frame_buy, inicial_com, iniciar, item, ler_buy, ler_etc, ler_painel, ler_send_item,
    npc_com_loja, vazio,
};
use super::repo::sem_quadro;
use super::suporte::ler_create_mob;

#[test]
fn buy_compra_debita_moeda_persiste_e_responde_eco_update_etc_send_item() {
    let npc = npc_com_loja(
        1000,
        1,
        (2116, 2110),
        vec![
            item(0, 591, 2, [[43, 4], [0, 0], [0, 0]]),
            item(1, 2000, 1, vazio()),
        ],
    );
    let inicial = inicial_com(500_000);
    let exp = inicial.exp;
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_buy(1000, 0, 3, 1)).expect("Buy");
    let eco = ler_buy(&mut a);
    assert_eq!(eco.coin, 375_000);
    assert_eq!(
        (eco.target_id, eco.target_inven_pos, eco.my_inven_pos),
        (1000, 0, 3)
    );
    let etc = ler_etc(&mut a);
    assert_eq!((etc.hold, etc.coin, etc.exp), (0, 375_000, exp));
    let send = ler_send_item(&mut a);
    assert_eq!((send.inv_type, send.slot), (1, 3));
    assert_eq!(send.item, [0x4f, 0x02, 61, 2, 43, 4, 0, 0]);
    let registros = comercio.registros();
    assert_eq!(registros.len(), 1);
    let troca = &registros[0];
    assert_eq!(
        (troca.moeda_esperada, troca.moeda_resultante),
        (500_000, 375_000)
    );
    assert_eq!(troca.slot, 19);
    assert_eq!(troca.item_esperado, None);
    assert_eq!(
        troca.item_resultante,
        Some(ItemResumo {
            index: 591,
            qty: 2,
            refine: 4,
            ..ItemResumo::VAZIO
        })
    );
    sem_quadro(&mut a, "compra não envia quadro extra");
}

#[test]
fn buy_override_aceita_saldo_igual_ao_preco() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(1, 2000, 1, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(1_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_buy(1000, 1, 0, 999_999)).expect("Buy");
    assert_eq!(ler_buy(&mut a).coin, 0, "override de 1000 debita tudo");
    assert_eq!(ler_etc(&mut a).coin, 0);
    let send = ler_send_item(&mut a);
    assert_eq!(send.item[..2], 2000i16.to_le_bytes());
    assert_eq!(comercio.registros().len(), 1);
    sem_quadro(&mut a, "compra com saldo igual não envia quadro extra");
}

#[test]
fn buy_sem_saldo_envia_painel_sem_persistir() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(100));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_buy(1000, 0, 0, 100)).expect("Buy");
    assert_eq!(ler_painel(&mut a), b"N\xe3o possui gold suficiente.");
    assert!(comercio.registros().is_empty());
    sem_quadro(&mut a, "sem saldo não envia quadro extra");
}

#[test]
fn buy_slot_ocupado_reenvia_item_real_sem_debitar() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 2000, 1, vazio())]);
    let mut inicial = inicial_com(500_000);
    inicial.carry[3] = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let (mut a, comercio) = iniciar(vec![npc], inicial);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_buy(1000, 0, 3, 1)).expect("Buy");
    let send = ler_send_item(&mut a);
    assert_eq!((send.inv_type, send.slot), (1, 3));
    assert_eq!(send.item, [0x4f, 0x02, 0, 0, 0, 0, 0, 0]);
    assert!(comercio.registros().is_empty());
    sem_quadro(&mut a, "slot ocupado só reenvia SendItem");
}

#[test]
fn buy_merchant_19_envia_painel_e_loja_distante_fecha_loja() {
    let perto = npc_com_loja(1000, 19, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let longe = npc_com_loja(1001, 1, (2140, 2100), vec![item(0, 591, 1, vazio())]);
    let (mut a, comercio) = iniciar(vec![perto, longe], inicial_com(500_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    a.write_all(&frame_buy(1000, 0, 0, 1)).expect("Buy 19");
    assert_eq!(
        ler_painel(&mut a),
        b"Pode comprar itens apenas do mercador."
    );
    a.write_all(&frame_buy(1001, 0, 0, 1)).expect("Buy longe");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CloseShop.wire());
    assert_eq!(pacote.len(), 12);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    assert!(comercio.registros().is_empty());
    sem_quadro(&mut a, "painel/CloseShop não persistem");
}

#[test]
fn buy_posicao_invalida_slot_vazio_e_fora_do_catalogo_silenciam() {
    let npc = npc_com_loja(
        1000,
        1,
        (2116, 2110),
        vec![item(0, 591, 1, vazio()), item(1, 999, 1, vazio())],
    );
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(500_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    for frame in [
        frame_buy(999, 0, 0, 1),
        frame_buy(1000, 0, 64, 1),
        frame_buy(1000, 27, 0, 1),
        frame_buy(1000, 5, 0, 1),
        frame_buy(1000, 1, 0, 1),
    ] {
        a.write_all(&frame).expect("Buy silencioso");
    }
    sem_quadro(&mut a, "recusas silenciosas não respondem");
    assert!(comercio.registros().is_empty());
}

#[test]
fn buy_falha_de_persistencia_nao_muta_estado_nem_responde() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 1, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(500_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    comercio.falhar_uma_vez(StoreError::VersionConflict);
    a.write_all(&frame_buy(1000, 0, 0, 1)).expect("Buy falho");
    a.write_all(&frame_buy(1000, 0, 0, 1)).expect("Buy válido");
    assert_eq!(ler_buy(&mut a).coin, 375_000, "saldo original preservado");
    assert_eq!(ler_etc(&mut a).coin, 375_000);
    assert_eq!(ler_send_item(&mut a).item[..2], 591i16.to_le_bytes());
    assert_eq!(
        comercio.registros().len(),
        1,
        "só a segunda compra persistiu"
    );
    sem_quadro(&mut a, "falha de persistência não responde");
}

#[test]
fn buy_repetido_no_mesmo_slot_reenvia_item_sem_novo_debito() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 2, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(500_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    let frame = frame_buy(1000, 0, 3, 1);
    a.write_all(&frame).expect("Buy");
    assert_eq!(ler_buy(&mut a).coin, 375_000);
    let _ = ler_etc(&mut a);
    assert_eq!(ler_send_item(&mut a).item[..2], 591i16.to_le_bytes());

    a.write_all(&frame).expect("Buy repetido");
    let send = ler_send_item(&mut a);
    assert_eq!((send.inv_type, send.slot), (1, 3));
    assert_eq!(send.item[..2], 591i16.to_le_bytes());
    assert_eq!(
        comercio.registros().len(),
        1,
        "repetição não debita de novo"
    );
    sem_quadro(&mut a, "slot ocupado só reenvia o item");
}

#[test]
fn buy_recarrega_moeda_do_personagem_depois_de_conflito() {
    let npc = npc_com_loja(1000, 1, (2116, 2110), vec![item(0, 591, 2, vazio())]);
    let (mut a, comercio) = iniciar(vec![npc], inicial_com(500_000));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Acessorios");
    let mut fresco = inicial_com(500_000);
    fresco.coin = 300_000;
    comercio.definir_personagem_recarregado(fresco);
    comercio.falhar_uma_vez(StoreError::VersionConflict);

    a.write_all(&frame_buy(1000, 0, 3, 1)).expect("Buy falho");
    a.write_all(&frame_buy(1000, 0, 3, 1)).expect("Buy válido");
    assert_eq!(ler_buy(&mut a).coin, 175_000);
    assert_eq!(ler_etc(&mut a).coin, 175_000);
    assert_eq!(ler_send_item(&mut a).item[..2], 591i16.to_le_bytes());
    let registros = comercio.registros();
    assert_eq!(registros.len(), 1);
    assert_eq!(registros[0].moeda_esperada, 300_000);
    sem_quadro(&mut a, "conflito ressincronizado não deixa quadro extra");
}
