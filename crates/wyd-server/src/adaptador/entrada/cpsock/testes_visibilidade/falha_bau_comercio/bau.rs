//! Queda depois de persistir no baú: moeda e item recuperam na ordem seguinte ou reconexão.

use std::io::Write;

use wyd_core::modelo::personagem::{BauDeConta, ItemBau};
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_protocol::payload::{TradingItem, UpdateCargoCoin, UpdateEtc, WirePayload, Withdraw};
use wyd_protocol::wire::opcode::Opcode;

use super::super::bau_suporte::{
    frame_parm, frame_trading, inicial, item, ler_cargo_coin, ler_saque, ler_send_item, npc_guarda,
    GUARDA,
};
use super::super::comercio_suporte::ler_etc;
use super::super::suporte::{abrir_com_cnf, selecionar};
use super::repo::RepoDeFalha;
use super::*;
use crate::dominio::comercio_npc::CatalogoDeLoja;

#[test]
fn deposito_com_queda_apos_persistir_recupera_na_ordem_seguinte_e_na_reconexao() {
    let personagem = inicial(500_000);
    let repo = RepoDeFalha::novo(
        personagem.clone(),
        BauDeConta {
            coin: 200_000,
            itens: Vec::new(),
        },
    );
    let sessoes = sessoes_de(&repo);
    let aberta = sessao_aberta(&sessoes, personagem.character_id);
    let central = cena_com_queda(
        &aberta,
        personagem,
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        Arc::new(CatalogoDeLoja::default()),
    );
    let guarda = central.guardar(aberta.session_id);

    let erro = executar_bau(
        &escritor_falho(),
        &sessoes,
        &aberta,
        &central,
        frame_parm(Opcode::Deposit, 100_000),
    );
    assert!(
        erro.is_err(),
        "a resposta falha depois de persistir o depósito"
    );
    let retrato = repo.retrato();
    assert_eq!(
        (retrato.personagem.coin, retrato.bau.coin),
        (400_000, 300_000)
    );
    assert_eq!((retrato.versao, retrato.operacoes), (1, 1));
    assert_eq!(
        central
            .personagem_da_sessao(aberta.session_id)
            .expect("em cena")
            .coin,
        400_000
    );

    let (saudavel, mut cliente) = escritor_saudavel();
    executar_bau(
        &saudavel,
        &sessoes,
        &aberta,
        &central,
        frame_parm(Opcode::Withdraw, 50_000),
    )
    .expect("a próxima ordem recupera o estado persistido");
    assert_eq!(ler_saque(&mut cliente), 50_000);
    assert_eq!(ler_cargo_coin(&mut cliente), 250_000);
    assert_eq!(ler_etc(&mut cliente).coin, 450_000);
    let retrato = repo.retrato();
    assert_eq!(
        (retrato.personagem.coin, retrato.bau.coin),
        (450_000, 250_000)
    );
    assert_eq!((retrato.versao, retrato.operacoes), (2, 2));

    drop(guarda);
    sessoes
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect("liberar sessão");
    let bind = subir_reconexao(
        &sessoes,
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        Arc::new(CatalogoDeLoja::default()),
    );
    let (mut reconectado, cnf) = abrir_com_cnf(&bind, "teste01");
    assert_eq!(
        cnf.sel.coin[3], 450_000,
        "a reconexão recebe a moeda persistida do personagem"
    );
    selecionar(&mut reconectado);
    super::super::suporte::ler_create_mob(&mut reconectado, GUARDA, (2116, 2110), b"Bau");

    reconectado
        .write_all(&frame_parm(Opcode::Withdraw, 10_000))
        .expect("Withdraw na reconexão");
    let eco = ler_pacote(&mut reconectado, Opcode::Withdraw);
    assert_eq!(
        Withdraw::decode_checked(&eco).expect("Withdraw").coin,
        10_000
    );
    let cargo = ler_pacote(&mut reconectado, Opcode::UpdateCargoCoin);
    assert_eq!(
        UpdateCargoCoin::decode_checked(&cargo)
            .expect("UpdateCargoCoin")
            .coin,
        240_000
    );
    assert_eq!(id_do_pacote(&cargo), 12, "client_id da nova sessão");
    let etc = ler_pacote(&mut reconectado, Opcode::UpdateEtc);
    assert_eq!(
        UpdateEtc::decode_checked(&etc).expect("UpdateEtc").coin,
        460_000
    );
    let retrato = repo.retrato();
    assert_eq!(
        (retrato.personagem.coin, retrato.bau.coin),
        (460_000, 240_000)
    );
    assert_eq!((retrato.versao, retrato.operacoes), (3, 3));
    assert_eq!(
        retrato.personagem.coin + retrato.bau.coin,
        700_000,
        "moeda total conservada"
    );
}

#[test]
fn trading_item_com_queda_apos_persistir_recupera_na_ordem_seguinte() {
    let mut personagem = inicial(500_000);
    personagem.carry[2] = item(591);
    personagem.pos_x = 2116;
    personagem.pos_y = 2100;
    let repo = RepoDeFalha::novo(
        personagem.clone(),
        BauDeConta {
            coin: 200_000,
            itens: vec![ItemBau {
                slot: 7,
                item: item(1553),
            }],
        },
    );
    let sessoes = sessoes_de(&repo);
    let aberta = sessao_aberta(&sessoes, personagem.character_id);
    let central = cena_com_queda(
        &aberta,
        personagem,
        vec![npc_guarda(GUARDA, 2, (2116, 2110))],
        Arc::new(CatalogoDeLoja::default()),
    );
    let guarda = central.guardar(aberta.session_id);

    let erro = executar_bau(
        &escritor_falho(),
        &sessoes,
        &aberta,
        &central,
        frame_trading(2, 7, 1, 2, i32::from(GUARDA)),
    );
    assert!(
        erro.is_err(),
        "a resposta falha depois de persistir a troca"
    );
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.carry[2], item(1553));
    assert_eq!(
        retrato.bau.itens[0],
        ItemBau {
            slot: 7,
            item: item(591),
        }
    );
    assert_eq!((retrato.versao, retrato.operacoes), (1, 1));
    assert_eq!(
        central
            .personagem_da_sessao(aberta.session_id)
            .expect("em cena")
            .carry[2],
        item(1553)
    );

    let (saudavel, mut cliente) = escritor_saudavel();
    executar_bau(
        &saudavel,
        &sessoes,
        &aberta,
        &central,
        frame_trading(1, 2, 2, 7, i32::from(GUARDA)),
    )
    .expect("a ordem seguinte usa os slots já trocados na cena");
    let eco: TradingItem =
        TradingItem::decode_checked(&ler_pacote(&mut cliente, Opcode::TradingItem))
            .expect("TradingItem");
    assert_eq!(
        (eco.dest_place, eco.dest_slot, eco.src_place, eco.src_slot),
        (1, 2, 2, 7)
    );
    let origem = ler_send_item(&mut cliente);
    assert_eq!((origem.inv_type, origem.slot), (2, 7));
    assert_eq!(origem.item[..2], 1553i16.to_le_bytes());
    let destino = ler_send_item(&mut cliente);
    assert_eq!((destino.inv_type, destino.slot), (1, 2));
    assert_eq!(destino.item[..2], 591i16.to_le_bytes());
    let retrato = repo.retrato();
    assert_eq!(retrato.personagem.carry[2], item(591));
    assert_eq!(
        retrato.bau.itens[0],
        ItemBau {
            slot: 7,
            item: item(1553),
        }
    );
    assert_eq!((retrato.versao, retrato.operacoes), (2, 2));
    drop(guarda);
}
