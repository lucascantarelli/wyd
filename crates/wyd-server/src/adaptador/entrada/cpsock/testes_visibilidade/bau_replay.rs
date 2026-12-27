//! Repetição e ressincronização de comandos do baú em loopback.

use wyd_core::modelo::personagem::{BauDeConta, ItemResumo};
use wyd_core::porta::core_repository::StoreError;

use super::bau_suporte::{
    abrir_bau, enviar, frame_trading, inicial, item, ler_send_item, ler_trading_item, npc_guarda,
    selecionar_com_guarda, GUARDA,
};
use super::repo::sem_quadro;
use crate::porta::bau::LocalDeItem;

#[test]
fn trading_item_para_slot_vazio_repetido_silencia_sem_segundo_movimento() {
    let mut p = inicial(0);
    p.carry[2] = item(591);
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        BauDeConta::default(),
        p,
    );
    selecionar_com_guarda(&mut a);

    let frame = frame_trading(2, 7, 1, 2, i32::from(GUARDA));
    enviar(&mut a, &frame);
    let eco = ler_trading_item(&mut a);
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (2, 7, 1, 2)
    );
    assert_eq!(ler_send_item(&mut a).item, [0u8; 8]);
    assert_eq!(ler_send_item(&mut a).item[..2], 591i16.to_le_bytes());

    enviar(&mut a, &frame);
    sem_quadro(&mut a, "repetição depois de mover não responde");
    assert_eq!(comercio.movimentos_bau().len(), 1);
}

#[test]
fn trading_item_recarrega_inventario_depois_de_conflito() {
    let mut p = inicial(0);
    p.carry[2] = item(591);
    let mut fresco = p.clone();
    fresco.carry[2] = ItemResumo::VAZIO;
    fresco.carry[3] = item(2000);
    let (mut a, comercio) = abrir_bau(
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        BauDeConta::default(),
        p,
    );
    selecionar_com_guarda(&mut a);
    comercio.definir_personagem_recarregado(fresco);
    comercio.falhar_item_uma_vez(StoreError::VersionConflict);

    enviar(&mut a, &frame_trading(2, 7, 1, 2, i32::from(GUARDA)));
    enviar(&mut a, &frame_trading(2, 9, 1, 3, i32::from(GUARDA)));
    let eco = ler_trading_item(&mut a);
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (2, 9, 1, 3),
        "a cena usa o inventário relido depois do conflito"
    );
    assert_eq!(ler_send_item(&mut a).item, [0u8; 8]);
    assert_eq!(ler_send_item(&mut a).item[..2], 2000i16.to_le_bytes());
    let movimentos = comercio.movimentos_bau();
    assert_eq!(movimentos.len(), 1);
    assert_eq!(movimentos[0].origem, LocalDeItem::Mochila { slot: 3 });
    assert_eq!(movimentos[0].origem_esperada, Some(item(2000)));
    sem_quadro(&mut a, "conflito ressincronizado não deixa quadro extra");
}
