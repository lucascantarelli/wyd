//! Loopback determinístico da corrida entre a gravação de HP 0 do ataque e o HP 2 do respawn.

use std::io::Write;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_protocol::payload::{PKInfo, RemoveMob, SetHpMp, UpdateEtc, UpdateScore, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::listener::processar_respawn_automatico;
use super::super::super::testes::{frame_restart, ler_resposta};
use super::super::super::visibilidade::CentralDeCena;
use super::super::combate::atacar_one;
use super::super::repo::{
    bloquear_primeiro_hp, sem_quadro, servidor_de_combate_com_portao_hp, RegistroDeHp,
};
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

#[test]
fn respawn_espera_hp_zero_do_ataque_e_grava_hp_dois_depois() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let (portao, hp0_entrou, liberar_hp0) = bloquear_primeiro_hp(0);
    let cena = Arc::new(CentralDeCena::nova());
    let espera = cena.observar_espera_hp0();
    let (bind, comercio, _sessoes) = servidor_de_combate_com_portao_hp(
        atacante,
        alvo,
        CatalogoDeHabilidades::default(),
        Arc::clone(&hp),
        portao,
        cena,
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 901);
    hp0_entrou.recv().expect("HP 0 entrou na gravação");
    b.write_all(&frame_restart(902, 9)).expect("Restart de B");
    let sessao = espera.recv().expect("respawn aguardando o HP 0");
    assert_eq!(sessao.get(), 12);
    assert!(
        hp.lock().expect("hp gravado").is_empty(),
        "HP 2 não pode gravar enquanto o HP 0 está bloqueado"
    );

    liberar_hp0.send(()).expect("libera o HP 0");
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(pacote.len(), SetHpMp::WIRE_LEN);
    let hpmp = SetHpMp::decode_checked(&pacote).expect("SetHpMp");
    assert_eq!(hpmp.hp, 2);
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);

    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0), (12, 34, 2)],
        "HP 0 do ataque precisa ser gravado antes do HP 2 do respawn"
    );
    assert_eq!(
        comercio
            .personagem_persistido(34)
            .expect("personagem persistido")
            .hp,
        2,
        "o respawn precisa prevalecer no estado persistido"
    );
    drop((a, b));
}

#[test]
fn watchdog_e_restart_manual_disputam_o_morto_e_so_um_renasce() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let (portao, hp0_entrou, liberar_hp0) = bloquear_primeiro_hp(0);
    let cena = Arc::new(CentralDeCena::nova());
    let espera_hp0 = cena.observar_espera_hp0();
    let (bind, comercio, sessoes) = servidor_de_combate_com_portao_hp(
        atacante,
        alvo,
        CatalogoDeHabilidades::default(),
        Arc::clone(&hp),
        portao,
        cena.clone(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 901);
    hp0_entrou.recv().expect("HP 0 entrou na gravação");
    let cena_watchdog = Arc::clone(&cena);
    let sessoes_watchdog = Arc::clone(&sessoes);
    let watchdog = std::thread::spawn(move || {
        processar_respawn_automatico(&sessoes_watchdog, &cena_watchdog, i64::MAX);
    });
    let sessao = espera_hp0.recv().expect("watchdog aguardando o HP 0");
    assert_eq!(sessao.get(), 12, "o watchdog reivindicou B");

    b.write_all(&frame_restart(902, 9)).expect("Restart de B");
    sem_quadro(
        &mut b,
        "o Restart manual perdedor não responde enquanto o watchdog espera o HP 0",
    );
    b.set_nonblocking(false).expect("volta ao modo bloqueante");

    liberar_hp0.send(()).expect("libera o HP 0");
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(SetHpMp::decode_checked(&pacote).expect("SetHpMp").hp, 2);
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    sem_quadro(
        &mut b,
        "o Restart manual perdedor não envia Action duplicada",
    );
    watchdog.join().expect("watchdog terminou");
    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0), (12, 34, 2)],
        "só o vencedor grava o HP 2"
    );
    assert_eq!(
        comercio
            .personagem_persistido(34)
            .expect("personagem persistido")
            .hp,
        2
    );
    drop((a, b));
}
