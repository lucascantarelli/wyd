//! Loopback do corpo antigo em `mortos`: `registrar` descarta o corpo e um
//! `Restart` posterior não o revive.

use std::io::Write;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{PKInfo, RemoveMob};

use super::super::super::testes::frame_restart;
use super::super::super::visibilidade::CentralDeCena;
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::repo::{escritor_falho, sem_quadro, servidor_de_combate_com_cena, RegistroDeHp};
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

#[test]
fn registrar_descarta_corpo_antigo_e_restart_posterior_nao_o_revive() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) = servidor_de_combate_com_cena(
        atacante,
        alvo.clone(),
        CatalogoDeHabilidades::default(),
        Arc::clone(&hp),
        Arc::clone(&cena),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 981);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let resposta = ler_resposta_attack_one(&mut a, 981);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);

    let sessao_b = SessionId::novo(12);
    assert!(
        cena.trancar_mortos().contains_key(&sessao_b),
        "o corpo de B está em mortos depois da morte"
    );
    cena.registrar(sessao_b, escritor_falho(), alvo);
    assert!(
        !cena.trancar_mortos().contains_key(&sessao_b),
        "registrar limpa o corpo antigo de mortos"
    );
    assert!(
        cena.personagem_da_sessao(sessao_b).is_some(),
        "B voltou à cena pelo registrar"
    );

    b.write_all(&frame_restart(92, 9)).expect("Restart de B");
    let (cabecalho, action) = ler_action(&mut b, 12);
    assert_eq!(cabecalho.key_word, 9);
    assert_eq!((action.pos_x, action.pos_y), (2118, 2100));
    assert_eq!((action.target_x, action.target_y), (2096, 2096));
    assert_eq!((action.effect, action.speed), (1, 2));
    sem_quadro(
        &mut b,
        "Restart posterior não manda UpdateScore, SetHpMp nem UpdateEtc do corpo descartado",
    );
    assert_eq!(
        *hp.lock().expect("hp gravado"),
        vec![(12, 34, 0)],
        "corpo descartado não grava HP 2 pelo respawn"
    );
    assert_eq!(
        comercio
            .personagem_persistido(34)
            .expect("personagem persistido")
            .hp,
        0
    );
    drop((a, b));
}
