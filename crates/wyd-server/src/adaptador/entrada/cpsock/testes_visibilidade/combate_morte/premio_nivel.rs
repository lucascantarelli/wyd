//! Loopback do prêmio de nível no abate: `SendItem` do prêmio no slot relativo
//! da mochila (0..63) e nenhum `SendItem` extra quando não há prêmio.

use std::net::TcpStream;

use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::{CreateMob, PKInfo, RemoveMob, SendItem, UpdateEtc, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::ler_resposta;
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::comercio_suporte::{catalogo, ler_send_item, mob_combatente};
use super::super::repo::{
    sem_quadro, servidor_com_dois_clientes_com_npcs_e_comercio, servidor_com_equipe_e_comercio,
};
use super::super::suporte::{
    abrir, ler_create_mob, ler_motion, ler_pk_info, ler_remove_mob, ler_update_score, selecionar,
};
use super::atacante_de_abate;
use crate::dominio::npc::{ItemNpc, NpcPronto};

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn mob_sem_drop() -> NpcPronto {
    let mut mob = mob_combatente();
    mob.carry[11] = ItemNpc::default();
    mob
}

fn ler_create_mob_do_level_up(stream: &mut TcpStream) -> CreateMob {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho CreateMob");
    assert_eq!(cabecalho.id, 30000);
    CreateMob::decode_checked(&pacote).expect("CreateMob do level-up")
}

fn abater_com_level_up(stream: &mut TcpStream) -> UpdateEtc {
    atacar_one(stream, 1000, 931);
    let resposta = ler_resposta_attack_one(stream, 931);
    assert!(
        resposta.dam[0].damage >= 10,
        "dano letal: {}",
        resposta.dam[0].damage
    );
    ler_remove_mob(stream, 1000, RemoveMob::DEATH);
    let score = ler_update_score(stream, 11, 0);
    assert_eq!(score.level, 5, "nível 6 do banco sai 0-based no fio");
    ler_motion(stream, 11, 14, 3);
    let mob = ler_create_mob_do_level_up(stream);
    assert_eq!(mob.mob_id, 11);
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    UpdateEtc::decode_checked(&pacote).expect("UpdateEtc")
}

fn indice_do_item(pacote: &SendItem) -> i16 {
    i16::from_le_bytes([pacote.item[0], pacote.item[1]])
}

fn ler_send_item_de(stream: &mut TcpStream, client_id: u16) -> SendItem {
    loop {
        let (opcode, pacote) = ler_resposta(stream);
        if opcode == Opcode::SendItem.wire() {
            assert_eq!(pacote.len(), SendItem::WIRE_LEN);
            assert_eq!(
                Header::decode(&pacote).expect("cabeçalho SendItem").id,
                client_id
            );
            return SendItem::decode_checked(&pacote).expect("SendItem");
        }
    }
}

#[test]
fn level_up_envia_send_item_do_premio_de_nivel_no_slot_correto() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    comercio.definir_premio_de_nivel(item(1147));
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    let etc = abater_com_level_up(&mut a);
    assert_eq!(etc.exp, 4_250);

    let envio_drop = ler_send_item(&mut a);
    assert_eq!((envio_drop.inv_type, envio_drop.slot), (1, 0));
    assert_eq!(indice_do_item(&envio_drop), 591);

    let premio = ler_send_item(&mut a);
    assert_eq!(
        (premio.inv_type, premio.slot),
        (1, 1),
        "Carry[1] é o primeiro slot livre depois do drop em Carry[0]"
    );
    assert_eq!(indice_do_item(&premio), 1147);

    sem_quadro(&mut a, "level-up com prêmio não duplica SendItem");
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.carry[0].index, 591);
    assert_eq!(persistido.carry[1].index, 1147);
    drop(a);
}

#[test]
fn level_up_em_equipe_envia_premio_ao_membro_da_equipe() {
    let mut membro = atacante_de_abate();
    membro.account_id = AccountId::novo(8);
    membro.character_id = CharacterId::novo(34);
    membro.name = "Caçadora".to_owned();
    membro.pos_x = 2120;
    membro.pos_y = 2100;
    let (bind, comercio) = servidor_com_equipe_e_comercio(
        vec![mob_sem_drop()],
        catalogo(),
        [atacante_de_abate(), membro],
    );
    comercio.definir_premio_de_nivel(item(1147));
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut b);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    ler_create_mob(&mut b, 1000, (2117, 2100), b"Gremlin");
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);

    atacar_one(&mut a, 1000, 931);
    let resposta = ler_resposta_attack_one(&mut a, 931);
    assert!(
        resposta.dam[0].damage >= 10,
        "dano letal: {}",
        resposta.dam[0].damage
    );
    let premio = ler_send_item_de(&mut b, 12);
    assert_eq!(
        (premio.inv_type, premio.slot),
        (1, 0),
        "primeiro slot livre da mochila do membro"
    );
    assert_eq!(indice_do_item(&premio), 1147);
    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 2, "save do atacante e do membro da equipe");
    assert_eq!(
        (saves[1].level_expected, saves[1].level_after > 1),
        (1, true),
        "membro subiu de nível no abate em equipe"
    );
    let persistido = comercio
        .personagem_persistido(34)
        .expect("membro persistido");
    assert_eq!(persistido.carry[0].index, 1147);
    drop((a, b));
}

#[test]
fn level_up_sem_premio_de_nivel_nao_envia_send_item() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_sem_drop()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    let etc = abater_com_level_up(&mut a);
    assert_eq!(etc.exp, 4_250);
    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1);
    assert_eq!((saves[0].level_expected, saves[0].level_after), (1, 6));
    assert!(saves[0].items.is_empty());
    sem_quadro(&mut a, "level-up sem prêmio não envia SendItem");
    drop(a);
}

#[test]
fn level_up_sem_premio_envia_so_o_drop_e_nao_duplica_send_item() {
    let (bind, comercio) = servidor_com_dois_clientes_com_npcs_e_comercio(
        vec![mob_combatente()],
        catalogo(),
        atacante_de_abate(),
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    let etc = abater_com_level_up(&mut a);
    assert_eq!(etc.exp, 4_250);
    let envio_drop = ler_send_item(&mut a);
    assert_eq!((envio_drop.inv_type, envio_drop.slot), (1, 0));
    assert_eq!(indice_do_item(&envio_drop), 591);
    sem_quadro(&mut a, "sem prêmio de nível não há segundo SendItem");
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.carry[1].index, 0);
    drop(a);
}
