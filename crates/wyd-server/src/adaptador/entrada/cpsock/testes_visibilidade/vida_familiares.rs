//! Loopback de familiar na morte: Nyerds (769) salva a vítima.

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::{AttackOne, PKInfo, UpdateScore, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::combate::atacar_one;
use super::repo::sem_quadro;
use super::repo::servidor_de_combate_com_comercio;
use super::suporte::{abrir, ler_create_mob, ler_pk_info, personagem_de, selecionar};
use super::vida_apoio::{ler_send_item, ler_update_score, personagem_com_vida};

#[test]
fn nyerds_769_salva_na_morte_consome_carga_e_nao_remove_a_vitima() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_com_vida("Caçadora", 34, 8, 10, 5, 100, 50);
    alvo.equip[13] = ItemResumo {
        index: 769,
        qty: 1,
        refine: 2,
        ..ItemResumo::VAZIO
    };
    let observador = personagem_de("Guerreiro", 35, 9, (2317, 2300), 31_100, 0);
    let (bind, comercio) = servidor_de_combate_com_comercio(
        atacante,
        alvo,
        observador,
        CatalogoDeHabilidades::default(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2300, 2300), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    let (_, envio) = ler_send_item(&mut b);
    assert_eq!((envio.inv_type, envio.slot), (0, 13));
    assert_eq!(u16::from_le_bytes([envio.item[0], envio.item[1]]), 769);
    assert_eq!(envio.item[3], 1, "EF_SANC com uma carga restante");
    let (cabecalho, score_b) = ler_update_score(&mut b);
    assert_eq!(cabecalho.id, 12);
    assert_eq!(
        (score_b.hp, score_b.curr_hp),
        (100, 100),
        "Nyerds restaura HP cheio"
    );

    let mut ataque = None;
    let mut score_a = None;
    for _ in 0..2 {
        let (opcode, pacote) = ler_resposta(&mut a);
        if opcode == Opcode::AttackOne.wire() {
            let cabecalho = Header::decode(&pacote).expect("cabeçalho AttackOne");
            assert_eq!(cabecalho.client_tick, 921);
            let resposta = AttackOne::decode_checked(&pacote).expect("AttackOne");
            assert_eq!(resposta.dam[0].target_id, 12);
            assert!(resposta.dam[0].damage > 0);
            ataque = Some(resposta);
        } else if opcode == Opcode::UpdateScore.wire() {
            let cabecalho = Header::decode(&pacote).expect("cabeçalho UpdateScore");
            assert_eq!(cabecalho.id, 12);
            let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
            assert_eq!((score.hp, score.curr_hp), (100, 100));
            score_a = Some(score);
        } else {
            panic!("quadro inesperado no atacante: {opcode:#06x}");
        }
    }
    assert!(ataque.is_some(), "resposta AttackOne");
    assert!(
        score_a.is_some(),
        "UpdateScore do alvo salvo na vista do atacante"
    );
    sem_quadro(&mut a, "Nyerds não envia RemoveMob::DEATH");
    a.set_nonblocking(false).expect("volta ao modo bloqueante");
    sem_quadro(&mut b, "Nyerds não envia RemoveMob::DEATH");
    b.set_nonblocking(false).expect("volta ao modo bloqueante");

    let persistido = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(
        (persistido.equip[13].index, persistido.equip[13].refine),
        (769, 1)
    );
    assert_eq!(persistido.hp, 100);
    let save = comercio
        .recompensas()
        .into_iter()
        .find(|save| save.equip.is_some())
        .expect("save do Nyerds");
    let equip = save.equip.expect("mudança de Equip[13]");
    assert_eq!(equip.slot, 13);
    assert_eq!(
        equip.expected_item.map(|item| (item.index, item.refine)),
        Some((769, 2))
    );
    assert_eq!(
        equip.after_item.map(|item| (item.index, item.refine)),
        Some((769, 1))
    );
    assert!(save.items.is_empty());
    drop((a, b));
}
