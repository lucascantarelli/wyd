//! Loopback do item de morte 753/1726 em `Equip[13]`: a carga (`EF_SANC`, em
//! `refine`) cai no respawn, o item é limpo ao zerar e a mudança é persistida
//! junto do `SaveCharacterReward`.

use std::io::Write;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_protocol::payload::{PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::{frame_restart, ler_resposta};
use super::super::combate::{atacar_one, ler_resposta_attack_one};
use super::super::repo::servidor_de_combate_com_comercio;
use super::super::suporte::{
    abrir, abrir_com_cnf, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de,
    selecionar,
};

fn campo(item_de_morte: ItemResumo) -> (PersonagemResumo, PersonagemResumo, PersonagemResumo) {
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55;
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    alvo.equip[13] = item_de_morte;
    let observador = personagem_de("Guerreiro", 35, 9, (2317, 2300), 31_100, 0);
    (atacante, alvo, observador)
}

fn morrer_e_responder_restart(
    item_de_morte: ItemResumo,
) -> (
    String,
    std::sync::Arc<super::super::repo::ComercioDeTeste>,
    std::net::TcpStream,
    std::net::TcpStream,
) {
    let (atacante, alvo, observador) = campo(item_de_morte);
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
    ler_create_mob(&mut a, 12, (2302, 2300), b"Ca\xE7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let resposta = ler_resposta_attack_one(&mut a, 921);
    assert_eq!(resposta.dam[0].damage, 10);
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);

    b.write_all(&frame_restart(91, 9)).expect("Restart de B");
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = wyd_protocol::payload::UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, _) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = wyd_protocol::payload::UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(etc.exp, 199_603);
    (bind, comercio, a, b)
}

#[test]
fn restart_decrementa_carga_do_item_de_morte_753_em_equip_13_e_persiste() {
    let item = ItemResumo {
        index: 753,
        qty: 1,
        refine: 2,
        ..ItemResumo::VAZIO
    };
    let (bind, comercio, a, b) = morrer_e_responder_restart(item);
    let vitima = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(
        (vitima.equip[13].index, vitima.equip[13].refine),
        (753, 1),
        "carga decrementada e persistida junto do respawn"
    );
    let save = comercio
        .recompensas()
        .into_iter()
        .find(|save| save.equip.is_some())
        .expect("save com mudança de equipamento");
    let equip = save.equip.expect("mudança de Equip[13]");
    assert_eq!(equip.slot, 13);
    assert_eq!(
        equip.expected_item.map(|item| (item.index, item.refine)),
        Some((753, 2))
    );
    assert_eq!(
        equip.after_item.map(|item| (item.index, item.refine)),
        Some((753, 1))
    );
    assert!(save.items.is_empty(), "PKDrop desligado: mochila intacta");

    let (_relogin, cnf) = abrir_com_cnf(&bind, "teste02");
    assert_eq!(cnf.sel.equip[3][13].index, 753);
    assert_eq!(
        cnf.sel.equip[3][13].effect,
        [[43, 1], [0, 0], [0, 0]],
        "EF_SANC 43 com a carga restante no fio"
    );
    drop((a, b));
}

#[test]
fn restart_limpa_item_de_morte_1726_ao_zerar_carga_e_persiste() {
    let item = ItemResumo {
        index: 1726,
        qty: 1,
        refine: 1,
        ..ItemResumo::VAZIO
    };
    let (bind, comercio, a, b) = morrer_e_responder_restart(item);
    let vitima = comercio
        .personagem_persistido(34)
        .expect("vítima persistida");
    assert_eq!(
        vitima.equip[13],
        ItemResumo::VAZIO,
        "carga zerou: Equip[13] limpo e persistido"
    );
    let save = comercio
        .recompensas()
        .into_iter()
        .find(|save| save.equip.is_some())
        .expect("save com mudança de equipamento");
    let equip = save.equip.expect("mudança de Equip[13]");
    assert_eq!(
        equip.expected_item.map(|item| (item.index, item.refine)),
        Some((1726, 1))
    );
    assert_eq!(equip.after_item, None, "linha do slot removida");

    let (_relogin, cnf) = abrir_com_cnf(&bind, "teste02");
    assert_eq!(cnf.sel.equip[3][13].index, 0, "slot vazio no relogin");
    drop((a, b));
}
