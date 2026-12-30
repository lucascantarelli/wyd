//! Loopback de vida: poção (`UseItem`) e regeneração de 1 s.

use std::io::Write;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::PKInfo;

use super::super::regeneracao::processar_regeneracao;
use super::super::visibilidade::CentralDeCena;
use super::repo::sem_quadro;
use super::repo::{servidor_de_combate_com_cena, RegistroDeHp};
use super::suporte::{abrir, ler_create_mob, ler_pk_info, selecionar};
use super::vida_apoio::{
    frame_use_item, ler_send_item, ler_set_hpmp, ler_update_score, personagem_com_vida,
    RelogioFixoMs,
};
use crate::porta::relogio::RelogioDeParede;

#[test]
fn useitem_consome_pocao_soma_alvo_e_persiste_com_delay_de_100ms() {
    let mut a = personagem_com_vida("Aprendiz", 33, 7, 10, 5, 100, 50);
    a.carry[16] = ItemResumo {
        index: 401,
        qty: 120,
        ..ItemResumo::VAZIO
    };
    a.carry[17] = ItemResumo {
        index: 406,
        qty: 120,
        ..ItemResumo::VAZIO
    };
    let b = personagem_com_vida("Caçadora", 34, 8, 10, 5, 100, 50);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let relogio = RelogioFixoMs::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_use_item(1, 16, 1))
        .expect("UseItem 401");
    let (cabecalho, envio) = ler_send_item(&mut stream);
    assert_eq!(cabecalho.id, 11);
    assert_eq!((envio.inv_type, envio.slot), (1, 16));
    assert_eq!(u16::from_le_bytes([envio.item[0], envio.item[1]]), 401);
    assert_eq!(envio.item[3], 119, "EF_AMOUNT com 119 unidades");
    let (cabecalho, hpmp) = ler_set_hpmp(&mut stream);
    assert_eq!(cabecalho.id, 11);
    assert_eq!(
        (hpmp.hp, hpmp.mp, hpmp.req_hp, hpmp.req_mp),
        (10, 5, 100, 5),
        "401 soma 200 em ReqHp limitado ao máximo"
    );

    relogio.definir(1_050);
    stream
        .write_all(&frame_use_item(1, 16, 2))
        .expect("UseItem dentro do delay");
    let (_, envio) = ler_send_item(&mut stream);
    assert_eq!(envio.item[3], 119, "delay não consome");
    sem_quadro(&mut stream, "delay não envia SetHpMp");
    stream
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");

    relogio.definir(1_100);
    stream
        .write_all(&frame_use_item(1, 16, 3))
        .expect("UseItem após 100ms");
    let (_, envio) = ler_send_item(&mut stream);
    assert_eq!(envio.item[3], 118);
    let (_, hpmp) = ler_set_hpmp(&mut stream);
    assert_eq!((hpmp.req_hp, hpmp.req_mp), (100, 5));
    assert_eq!(
        comercio
            .personagem_persistido(33)
            .expect("personagem persistido")
            .carry[16]
            .qty,
        118
    );

    relogio.definir(1_300);
    stream
        .write_all(&frame_use_item(1, 17, 4))
        .expect("UseItem 406");
    let (_, envio) = ler_send_item(&mut stream);
    assert_eq!(u16::from_le_bytes([envio.item[0], envio.item[1]]), 406);
    assert_eq!(envio.item[3], 119);
    let (_, hpmp) = ler_set_hpmp(&mut stream);
    assert_eq!(
        (hpmp.hp, hpmp.mp, hpmp.req_hp, hpmp.req_mp),
        (10, 5, 100, 50),
        "406 soma 200 em ReqMp limitado ao máximo"
    );

    let saves = comercio.recompensas();
    let mudancas: Vec<_> = saves
        .iter()
        .flat_map(|save| save.items.iter())
        .map(|mudanca| {
            (
                mudanca.slot,
                mudanca.expected_item.map(|item| (item.index, item.qty)),
                mudanca.after_item.map(|item| (item.index, item.qty)),
            )
        })
        .collect();
    assert_eq!(
        mudancas,
        vec![
            (16, Some((401, 120)), Some((401, 119))),
            (16, Some((401, 119)), Some((401, 118))),
            (17, Some((406, 120)), Some((406, 119))),
        ]
    );
    drop(stream);
}

#[test]
fn regeneracao_natural_sobe_a_cada_10_ticks_e_envia_score_ao_proprio_e_a_vista() {
    let a = personagem_com_vida("Aprendiz", 33, 7, 10, 5, 100, 50);
    let b = personagem_com_vida("Caçadora", 34, 8, 100, 50, 100, 50);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let relogio = RelogioFixoMs::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let (bind, comercio, sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena.clone());
    let mut stream_a = abrir(&bind, "teste01");
    let mut stream_b = abrir(&bind, "teste02");
    selecionar(&mut stream_a);
    selecionar(&mut stream_b);
    ler_create_mob(&mut stream_a, 12, (2300, 2300), b"Ca\xE7adora");
    ler_pk_info(&mut stream_a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut stream_b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut stream_b, 11, PKInfo::NORMAL);

    for _ in 0..9 {
        processar_regeneracao(&sessoes, &cena);
    }
    sem_quadro(&mut stream_a, "9 ticks sem mudança");
    stream_a
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");
    assert!(
        comercio.personagem_persistido(33).is_none(),
        "tick sem mudança não persiste nem envia quadro"
    );

    processar_regeneracao(&sessoes, &cena);
    let (cabecalho, score_a) = ler_update_score(&mut stream_a);
    assert_eq!(cabecalho.id, 11);
    assert_eq!((score_a.hp, score_a.curr_hp), (40, 40));
    assert_eq!((score_a.mp, score_a.curr_mp), (35, 35));
    let (cabecalho, score_b) = ler_update_score(&mut stream_b);
    assert_eq!(cabecalho.id, 11, "observador recebe score do alvo");
    assert_eq!((score_b.hp, score_b.curr_hp), (40, 40));
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!((persistido.hp, persistido.mp), (40, 35));

    for _ in 10..20 {
        processar_regeneracao(&sessoes, &cena);
    }
    let (_, score_a) = ler_update_score(&mut stream_a);
    assert_eq!((score_a.hp, score_a.curr_hp), (70, 70));
    assert_eq!((score_a.mp, score_a.curr_mp), (50, 50));
    let (_, score_b) = ler_update_score(&mut stream_b);
    assert_eq!((score_b.hp, score_b.curr_hp), (70, 70));
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!((persistido.hp, persistido.mp), (70, 50));
    drop((stream_a, stream_b));
}

#[test]
fn regeneracao_so_de_mp_envia_hpmp_ao_proprio() {
    let a = personagem_com_vida("Aprendiz", 33, 7, 100, 5, 100, 50);
    let b = personagem_com_vida("Caçadora", 34, 8, 100, 50, 100, 50);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let relogio = RelogioFixoMs::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let (bind, comercio, sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena.clone());
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    for _ in 0..10 {
        processar_regeneracao(&sessoes, &cena);
    }
    let (cabecalho, hpmp) = ler_set_hpmp(&mut stream);
    assert_eq!(cabecalho.id, 11);
    assert_eq!(
        (hpmp.hp, hpmp.mp, hpmp.req_hp, hpmp.req_mp),
        (100, 35, 100, 35),
        "HP cheio mantém só o MP no SetHpMp"
    );
    sem_quadro(&mut stream, "só MP alterado não envia UpdateScore");
    stream
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!((persistido.hp, persistido.mp), (100, 35));
    drop(stream);
}
