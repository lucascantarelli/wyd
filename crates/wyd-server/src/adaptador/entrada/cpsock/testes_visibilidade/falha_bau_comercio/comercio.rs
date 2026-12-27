//! Queda depois de persistir no comércio: compra e venda recuperam na ordem seguinte ou reconexão.

use std::io::Write;

use wyd_core::modelo::personagem::{BauDeConta, ItemResumo};
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_protocol::payload::{Sell, SendItem, UpdateEtc, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::comercio_suporte::{
    catalogo, frame_buy, inicial_com, item, ler_buy, ler_etc, ler_send_item, npc_com_loja, vazio,
};
use super::super::comercio_venda::frame_sell;
use super::super::suporte::{abrir_com_cnf, selecionar};
use super::repo::RepoDeFalha;
use super::*;

#[test]
fn compra_com_queda_apos_persistir_recupera_na_ordem_seguinte_e_na_reconexao() {
    let npcs = vec![npc_com_loja(
        1000,
        1,
        (2116, 2110),
        vec![item(0, 591, 2, vazio()), item(1, 2000, 1, vazio())],
    )];
    let catalogo = catalogo();
    let personagem = inicial_com(500_000);
    let repo = RepoDeFalha::novo(personagem.clone(), BauDeConta::default());
    let sessoes = sessoes_de(&repo);
    let aberta = sessao_aberta(&sessoes, personagem.character_id);
    let central = cena_com_queda(&aberta, personagem, npcs.clone(), Arc::clone(&catalogo));
    let guarda = central.guardar(aberta.session_id);

    let erro = executar_comercio(
        &escritor_falho(),
        &sessoes,
        &aberta,
        &central,
        frame_buy(1000, 0, 3, 1),
    );
    assert!(
        erro.is_err(),
        "a resposta falha depois de persistir a compra"
    );
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.coin, 375_000);
    assert_eq!(retrato.personagem.carry[3].index, 591);
    assert_eq!((retrato.versao, retrato.operacoes), (1, 1));
    let em_cena = central
        .personagem_da_sessao(aberta.session_id)
        .expect("em cena");
    assert_eq!(em_cena.coin, 375_000);
    assert_eq!(em_cena.carry[3].index, 591);

    let (saudavel, mut cliente) = escritor_saudavel();
    executar_comercio(
        &saudavel,
        &sessoes,
        &aberta,
        &central,
        frame_buy(1000, 1, 4, 1),
    )
    .expect("a próxima compra debita do saldo persistido");
    assert_eq!(ler_buy(&mut cliente).coin, 374_000);
    assert_eq!(ler_etc(&mut cliente).coin, 374_000);
    let send = ler_send_item(&mut cliente);
    assert_eq!((send.inv_type, send.slot), (1, 4));
    assert_eq!(send.item[..2], 2000i16.to_le_bytes());
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.coin, 374_000);
    assert_eq!(retrato.personagem.carry[3].index, 591);
    assert_eq!(retrato.personagem.carry[4].index, 2000);
    assert_eq!((retrato.versao, retrato.operacoes), (2, 2));

    drop(guarda);
    sessoes
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect("liberar sessão");
    let bind = subir_reconexao(&sessoes, npcs, catalogo);
    let (mut reconectado, cnf) = abrir_com_cnf(&bind, "teste01");
    assert_eq!(
        cnf.sel.coin[3], 374_000,
        "a reconexão recebe a moeda persistida da compra"
    );
    selecionar(&mut reconectado);
    super::super::suporte::ler_create_mob(&mut reconectado, 1000, (2116, 2110), b"Acessorios");

    reconectado
        .write_all(&frame_sell(1000, 1, 4))
        .expect("Sell na reconexão");
    let eco = ler_pacote(&mut reconectado, Opcode::Sell);
    assert_eq!(Sell::decode_checked(&eco).expect("Sell").my_pos, 4);
    let send = ler_pacote(&mut reconectado, Opcode::SendItem);
    assert_eq!(
        SendItem::decode_checked(&send).expect("SendItem").item,
        [0u8; 8]
    );
    assert_eq!(id_do_pacote(&send), 12, "client_id da nova sessão");
    let etc = ler_pacote(&mut reconectado, Opcode::UpdateEtc);
    assert_eq!(
        UpdateEtc::decode_checked(&etc).expect("UpdateEtc").coin,
        374_700
    );
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.coin, 374_700);
    assert_eq!(retrato.personagem.carry[4], ItemResumo::VAZIO);
    assert_eq!((retrato.versao, retrato.operacoes), (3, 3));
}

#[test]
fn venda_com_queda_apos_persistir_recupera_na_ordem_seguinte() {
    let npcs = vec![npc_com_loja(
        1000,
        1,
        (2116, 2110),
        vec![item(0, 591, 1, vazio())],
    )];
    let catalogo = catalogo();
    let item_venda = ItemResumo {
        index: 591,
        qty: 1,
        refine: 4,
        ..ItemResumo::VAZIO
    };
    let mut personagem = inicial_com(1_000);
    personagem.carry[3] = item_venda;
    personagem.carry[4] = item_venda;
    let repo = RepoDeFalha::novo(personagem.clone(), BauDeConta::default());
    let sessoes = sessoes_de(&repo);
    let aberta = sessao_aberta(&sessoes, personagem.character_id);
    let central = cena_com_queda(&aberta, personagem, npcs, catalogo);
    let guarda = central.guardar(aberta.session_id);

    let erro = executar_comercio(
        &escritor_falho(),
        &sessoes,
        &aberta,
        &central,
        frame_sell(1000, 1, 3),
    );
    assert!(
        erro.is_err(),
        "a resposta falha depois de persistir a venda"
    );
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.coin, 16_625);
    assert_eq!(retrato.personagem.carry[3], ItemResumo::VAZIO);
    assert_eq!(retrato.personagem.carry[4], item_venda);
    assert_eq!((retrato.versao, retrato.operacoes), (1, 1));
    assert_eq!(
        central
            .personagem_da_sessao(aberta.session_id)
            .expect("em cena")
            .coin,
        16_625
    );

    let (saudavel, mut cliente) = escritor_saudavel();
    executar_comercio(
        &saudavel,
        &sessoes,
        &aberta,
        &central,
        frame_sell(1000, 1, 4),
    )
    .expect("a venda seguinte credita sobre o saldo persistido");
    let eco = ler_pacote(&mut cliente, Opcode::Sell);
    assert_eq!(Sell::decode_checked(&eco).expect("Sell").my_pos, 4);
    assert_eq!(ler_send_item(&mut cliente).item, [0u8; 8]);
    assert_eq!(ler_etc(&mut cliente).coin, 32_250);
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.coin, 32_250);
    assert_eq!(retrato.personagem.carry[3], ItemResumo::VAZIO);
    assert_eq!(retrato.personagem.carry[4], ItemResumo::VAZIO);
    assert_eq!((retrato.versao, retrato.operacoes), (2, 2));
    drop(guarda);
}
