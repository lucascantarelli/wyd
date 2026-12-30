//! Loopback de skills no CPSock: catálogo, alcance, MP, Exterminar (22),
//! Julgamento (30), Tempestade (79), Canhão Guardião (97) e recusas.

use std::io::Write;
use std::net::TcpStream;

use wyd_core::dominio::combate::{CatalogoDeHabilidades, HabilidadeDeGolpe};
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Attack, AttackTwo, RemoveMob, TargetDamage, UpdateEtc, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::super::testes_selecao::personagem;
use super::combate::{ler_resposta_attack_one, montar_cena, sondar_action};
use super::comercio_suporte::{catalogo as catalogo_de_loja, ler_send_item, mob_combatente};
use super::repo::servidor_de_combate_com_mobs;
use super::suporte::{
    abrir, abrir_com_cnf, ler_create_mob, ler_motion, ler_remove_mob, ler_update_score, selecionar,
};

fn hab(
    indice: u16,
    instance_type: u8,
    valor: i32,
    mana: u16,
    max_target: u8,
    passive: bool,
) -> HabilidadeDeGolpe {
    HabilidadeDeGolpe {
        indice,
        mana_spent: mana,
        instance_type,
        instance_value: valor,
        affect_value: 0,
        passive,
        max_target,
        range_tiles: 5,
        aggressive: true,
        target_type: 1,
        party: false,
    }
}

fn catalogo() -> CatalogoDeHabilidades {
    CatalogoDeHabilidades::de_habilidades(&[
        hab(72, 2, 50, 10, 1, false),
        hab(73, 2, 50, 10, 1, true),
        hab(24, 1, 50, 10, 1, false),
        hab(74, 6, 50, 10, 1, false),
        hab(75, 2, 50, 9_999, 1, false),
        hab(76, 2, 50, 10, 1, false),
        hab(22, 2, 20, 0, 1, false),
        hab(30, 4, 100, 0, 1, false),
        hab(79, 1, 0, 10, 6, false),
        hab(97, 1, 100, 10, 1, false),
    ])
    .expect("catálogo de teste")
}

fn atacante(classe: i16, mascara: i64, mp: i32) -> PersonagemResumo {
    let mut r = personagem(3, "Aprendiz", 33);
    r.class = classe;
    r.account_id = AccountId::novo(7);
    r.pos_x = 2116;
    r.pos_y = 2100;
    r.hp = 31_100;
    r.current_score.hp = 31_100;
    r.mp = mp;
    r.current_score.mp = mp;
    r.current_score.damage = 100;
    r.current_score.ac = 0;
    r.current_score.dexterity = 0;
    r.current_score.strength = 50;
    r.current_score.intelligence = 100;
    r.magic = 0;
    r.critical = 0;
    r.learned_skill_mask = mascara;
    r.special = [0; 4];
    r.resist = [0; 4];
    r
}

fn alvo(x: i16) -> PersonagemResumo {
    let mut r = personagem(3, "Caçadora", 34);
    r.account_id = AccountId::novo(8);
    r.pos_x = x;
    r.pos_y = 2100;
    r.hp = 1_000_000;
    r.current_score.hp = 1_000_000;
    r.current_score.damage = 0;
    r.current_score.ac = 0;
    r.current_score.dexterity = 0;
    r.critical = 0;
    r.learned_skill_mask = 0;
    r.resist = [0; 4];
    r
}

fn frame_skill<const N: usize>(
    opcode: Opcode,
    skill_index: i16,
    alvos: [i32; N],
    tick: u32,
) -> Vec<u8> {
    let harm: [TargetDamage; N] = alvos.map(|target_id| TargetDamage {
        target_id,
        damage: -1,
    });
    let ataque = Attack::<N> {
        unk_1: [0; 4],
        current_hp: 0,
        unk_2: [0; 4],
        current_exp: 0,
        unk_0: 0,
        pos_x: 0,
        pos_y: 0,
        target_x: 0,
        target_y: 0,
        attacker_id: 0,
        progress: 0,
        motion: 0,
        skill_parm: 0,
        double_critical: 0,
        flag_local: 0,
        rsv: 0,
        current_mp: 0,
        skill_index,
        req_mp: 0,
        dam: harm,
    };
    let mut frame = vec![0u8; Attack::<N>::WIRE_LEN];
    ataque.encode_into(&mut frame).expect("corpo Attack");
    Header {
        size: Attack::<N>::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Attack");
    encode_in_place(&mut frame, 0).expect("ofuscação Attack");
    frame
}

fn enviar_skill_one(stream: &mut TcpStream, skill: i16, tick: u32) {
    stream
        .write_all(&frame_skill(Opcode::AttackOne, skill, [12], tick))
        .expect("AttackOne de skill");
}

#[test]
fn skill_do_catalogo_usa_alcance_da_skill_e_consome_mp() {
    let (mut a, _b) = montar_cena(atacante(3, 1 << 0, 100), alvo(2120), catalogo());
    enviar_skill_one(&mut a, 72, 801);
    let resposta = ler_resposta_attack_one(&mut a, 801);
    assert_eq!(resposta.skill_index, 72);
    assert_eq!(resposta.req_mp, 90);
    assert_eq!(resposta.current_mp, 90);
    assert_eq!(resposta.progress, 0);
    assert_eq!(resposta.double_critical, 0);
    assert!(resposta.dam[0].damage > 0);
}

#[test]
fn tempestade_79_atinge_os_dois_alvos_do_attack_two() {
    let (mut a, _b) = montar_cena(atacante(3, 1 << 7, 100), alvo(2120), catalogo());
    let frame = frame_skill(Opcode::AttackTwo, 79, [12, 999], 811);
    a.write_all(&frame).expect("AttackTwo de skill");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::AttackTwo.wire());
    let resposta = AttackTwo::decode_checked(&pacote).expect("AttackTwo");
    assert!(resposta.dam[0].damage > 0);
    assert_eq!(resposta.dam[1].target_id, 12);
    assert!(resposta.dam[1].damage > 0);
    assert_eq!(resposta.current_mp, 90);
    assert_eq!(resposta.req_mp, 90);
}

#[test]
fn exterminar_22_zera_o_mp_do_conjurador() {
    let (mut a, _b) = montar_cena(atacante(0, 1 << 22, 500), alvo(2120), catalogo());
    enviar_skill_one(&mut a, 22, 821);
    let resposta = ler_resposta_attack_one(&mut a, 821);
    assert_eq!(resposta.current_mp, 0);
    assert_eq!(resposta.req_mp, 0, "skill 22 zera ReqMp (combat.go:758)");
    assert!(resposta.dam[0].damage > 0);
}

#[test]
fn julgamento_30_reduz_o_hp_do_conjurador() {
    let (mut a, _b) = montar_cena(atacante(1, 1 << 6, 100), alvo(2120), catalogo());
    enviar_skill_one(&mut a, 30, 831);
    let resposta = ler_resposta_attack_one(&mut a, 831);
    assert_eq!(resposta.current_hp, 31_100 / 6 + 1);
    assert!(resposta.dam[0].damage > 0);
}

#[test]
fn canhao_97_aplica_dano_de_sephira() {
    let (mut a, _b) = montar_cena(atacante(3, 1 << 1, 100), alvo(2120), catalogo());
    enviar_skill_one(&mut a, 97, 841);
    let resposta = ler_resposta_attack_one(&mut a, 841);
    assert!(resposta.dam[0].damage > 0);
    assert_eq!(resposta.current_mp, 90);
    assert_eq!(resposta.req_mp, 90);
}

#[test]
fn recusas_de_skill_nao_respondem_nem_consomem_cooldown() {
    let (mut a, _b) = montar_cena(
        atacante(3, (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3), 10),
        alvo(2120),
        catalogo(),
    );
    for (passo, skill) in [73i16, 24, 74, 75, 76].into_iter().enumerate() {
        let tick = 851 + u32::try_from(passo).expect("passo") * 2;
        enviar_skill_one(&mut a, skill, tick);
        sondar_action(&mut a, tick + 1);
    }
    enviar_skill_one(&mut a, 72, 861);
    let resposta = ler_resposta_attack_one(&mut a, 861);
    assert_eq!(resposta.current_mp, 0);
    assert!(resposta.dam[0].damage > 0);
}

#[test]
fn skill_que_abate_mob_persiste_mp_e_ouro_e_o_relogin_le_os_dois() {
    let mut inicial = atacante(3, 1 << 0, 100);
    inicial.level = 1;
    inicial.exp = 0;
    inicial.coin = 1_000;
    inicial.current_score.level = 1;
    inicial.base_score.level = 1;
    let (bind, comercio) = servidor_de_combate_com_mobs(
        vec![mob_combatente()],
        catalogo_de_loja(),
        catalogo(),
        inicial,
    );
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2117, 2100), b"Gremlin");

    a.write_all(&frame_skill(Opcode::AttackOne, 72, [1000], 931))
        .expect("AttackOne de skill");
    let resposta = ler_resposta_attack_one(&mut a, 931);
    assert_eq!(resposta.current_mp, 90);
    assert_eq!(resposta.current_exp, 4_250);
    ler_remove_mob(&mut a, 1000, RemoveMob::DEATH);
    let score = ler_update_score(&mut a, 11, 0);
    assert_eq!((score.level, score.curr_mp), (5, 90));
    ler_motion(&mut a, 11, 14, 3);
    ler_create_mob(&mut a, 11, (2116, 2100), b"Aprendiz");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert!(
        etc.coin >= 1_000,
        "o portão UNKGOLD pode não abrir; saldo nunca diminui"
    );
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));

    let saves = comercio.recompensas();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].coin_after, i64::from(etc.coin));
    assert_eq!((saves[0].exp_after, saves[0].level_after), (4_250, 6));

    let (_b, cnf) = abrir_com_cnf(&bind, "teste01");
    assert_eq!(cnf.sel.score[3].mp, 90, "MP persistido no relogin");
    assert_eq!(cnf.sel.coin[3], etc.coin, "ouro persistido no relogin");
    assert_eq!(cnf.sel.exp[3], 4_250);
    assert_eq!(cnf.sel.score[3].level, 5);
}
