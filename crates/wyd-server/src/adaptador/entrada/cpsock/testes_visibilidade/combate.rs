//! Loopback de `Attack`/`AttackOne`/`AttackTwo` no CPSock: alcance, cooldown,
//! acerto, morte e alvo fora da vista.

use std::io::Write;
use std::net::TcpStream;

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    Attack, AttackOne, AttackTwo, PKInfo, RemoveMob, TargetDamage, WirePayload,
};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::passo::frame_action;
use super::repo::servidor_de_combate_com_habilidades;
use super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

use wyd_core::dominio::combate::CatalogoDeHabilidades;

pub(super) fn montar_cena(
    a: PersonagemResumo,
    b: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
) -> (TcpStream, TcpStream) {
    let pos_a_u16 = (
        u16::try_from(a.pos_x).expect("x A"),
        u16::try_from(a.pos_y).expect("y A"),
    );
    let pos_b_u16 = (
        u16::try_from(b.pos_x).expect("x B"),
        u16::try_from(b.pos_y).expect("y B"),
    );
    let bind = servidor_de_combate_com_habilidades(a, b, catalogo);
    let mut cliente_a = abrir(&bind, "teste01");
    let mut cliente_b = abrir(&bind, "teste02");
    selecionar(&mut cliente_a);
    selecionar(&mut cliente_b);
    ler_create_mob(&mut cliente_a, 12, pos_b_u16, b"Ca\xe7adora");
    ler_pk_info(&mut cliente_a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut cliente_b, 11, pos_a_u16, b"Aprendiz");
    ler_pk_info(&mut cliente_b, 11, PKInfo::NORMAL);
    (cliente_a, cliente_b)
}

fn cena(pos_a: (i16, i16), pos_b: (i16, i16), dano_a: i32, hp_b: i32) -> (TcpStream, TcpStream) {
    let a = personagem_de("Aprendiz", 33, 7, pos_a, 31_100, dano_a);
    let b = personagem_de("Caçadora", 34, 8, pos_b, hp_b, 0);
    montar_cena(a, b, CatalogoDeHabilidades::default())
}

fn frame_attack<const N: usize>(opcode: Opcode, dam: [TargetDamage; N], tick: u32) -> Vec<u8> {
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
        skill_index: 0,
        req_mp: 0,
        dam,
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

pub(super) fn atacar_one(stream: &mut TcpStream, alvo: i32, tick: u32) {
    let frame = frame_attack::<1>(
        Opcode::AttackOne,
        [TargetDamage {
            target_id: alvo,
            damage: 0,
        }],
        tick,
    );
    stream.write_all(&frame).expect("AttackOne");
}

pub(super) fn ler_resposta_attack_one(stream: &mut TcpStream, tick: u32) -> AttackOne {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::AttackOne.wire());
    assert_eq!(pacote.len(), AttackOne::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho AttackOne");
    assert_eq!(cabecalho.client_tick, tick);
    AttackOne::decode_checked(&pacote).expect("AttackOne")
}

pub(super) fn atacar_two(stream: &mut TcpStream, alvos: [i32; 2], tick: u32) {
    let dam = alvos.map(|target_id| TargetDamage {
        target_id,
        damage: 0,
    });
    let frame = frame_attack::<2>(Opcode::AttackTwo, dam, tick);
    stream.write_all(&frame).expect("AttackTwo");
}

pub(super) fn ler_resposta_attack_two(stream: &mut TcpStream, tick: u32) -> AttackTwo {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::AttackTwo.wire());
    assert_eq!(pacote.len(), AttackTwo::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho AttackTwo");
    assert_eq!(cabecalho.client_tick, tick);
    AttackTwo::decode_checked(&pacote).expect("AttackTwo")
}

pub(super) fn sondar_action(stream: &mut TcpStream, tick: u32) {
    stream
        .write_all(&frame_action((2116, 2100), (2116, 2100), 2, tick))
        .expect("Action de sonda");
    let (cabecalho, _) = ler_action(stream, 30000);
    assert_eq!(
        cabecalho.client_tick, tick,
        "o próximo quadro deve ser o Action da sonda, não uma resposta de ataque"
    );
}

#[test]
fn ataque_one_no_alcance_acerta_e_responde_dano() {
    let (mut a, _b) = cena((2116, 2100), (2118, 2100), 10, 100);
    atacar_one(&mut a, 12, 501);
    let resposta = ler_resposta_attack_one(&mut a, 501);
    assert_eq!(resposta.attacker_id, 11);
    assert_eq!((resposta.pos_x, resposta.pos_y), (2116, 2100));
    assert_eq!(resposta.current_hp, 31_100);
    assert_eq!(resposta.current_mp, 10_050);
    assert_eq!(resposta.current_exp, 6_250_000);
    assert_eq!(resposta.dam[0].target_id, 12);
    assert!(
        (4..=5).contains(&resposta.dam[0].damage),
        "dano PvP do ataque 10: {}",
        resposta.dam[0].damage
    );
}

#[test]
fn ataque_fora_do_alcance_nao_responde_nem_consome_cooldown() {
    let (mut a, _b) = cena((2116, 2100), (2120, 2100), 10, 100);
    atacar_one(&mut a, 12, 502);
    sondar_action(&mut a, 503);
}

#[test]
fn cooldown_bloqueia_o_segundo_ataque_imediato() {
    let (mut a, _b) = cena((2116, 2100), (2118, 2100), 10, 100);
    atacar_one(&mut a, 12, 504);
    let primeiro = ler_resposta_attack_one(&mut a, 504);
    assert!((4..=5).contains(&primeiro.dam[0].damage));
    atacar_one(&mut a, 12, 505);
    sondar_action(&mut a, 506);
}

#[test]
fn ataque_letal_limita_o_dano_e_emite_remove_mob_death() {
    let (mut a, _b) = cena((2116, 2100), (2118, 2100), 50, 10);
    atacar_one(&mut a, 12, 507);
    let resposta = ler_resposta_attack_one(&mut a, 507);
    assert_eq!(
        resposta.dam[0],
        TargetDamage {
            target_id: 12,
            damage: 10,
        }
    );
    ler_remove_mob(&mut a, 12, RemoveMob::DEATH);
}

#[test]
fn alvo_fora_da_vista_e_recusado_sem_resposta() {
    let (mut a, mut b) = cena((2116, 2100), (2118, 2100), 10, 100);
    b.write_all(&frame_action((2118, 2100), (2140, 2100), 2, 601))
        .expect("Action para longe");
    let (_, action_b) = ler_action(&mut b, 30000);
    assert_eq!((action_b.target_x, action_b.target_y), (2140, 2100));
    let (_, action_a) = ler_action(&mut a, 12);
    assert_eq!((action_a.target_x, action_a.target_y), (2140, 2100));
    ler_remove_mob(&mut a, 12, RemoveMob::OUT_OF_VIEW);
    atacar_one(&mut a, 12, 602);
    sondar_action(&mut a, 603);
}

#[test]
fn attack_two_aceita_alvo_valido_e_zera_o_fora_da_vista() {
    let (mut a, _b) = cena((2116, 2100), (2118, 2100), 10, 100);
    let frame = frame_attack::<2>(
        Opcode::AttackTwo,
        [
            TargetDamage {
                target_id: 12,
                damage: 0,
            },
            TargetDamage {
                target_id: 999,
                damage: 0,
            },
        ],
        701,
    );
    a.write_all(&frame).expect("AttackTwo");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::AttackTwo.wire());
    assert_eq!(pacote.len(), AttackTwo::WIRE_LEN);
    assert_eq!(
        Header::decode(&pacote)
            .expect("cabeçalho AttackTwo")
            .client_tick,
        701
    );
    let resposta = AttackTwo::decode_checked(&pacote).expect("AttackTwo");
    assert_eq!(resposta.dam[0].target_id, 12);
    assert!((4..=5).contains(&resposta.dam[0].damage));
    assert_eq!(
        resposta.dam[1],
        TargetDamage {
            target_id: 999,
            damage: 0,
        }
    );
}

#[test]
fn attack_full_usa_o_mesmo_handler_e_responde_com_13_alvos() {
    let (mut a, _b) = cena((2116, 2100), (2118, 2100), 10, 100);
    let mut alvos = [TargetDamage::default(); 13];
    alvos[0] = TargetDamage {
        target_id: 12,
        damage: 0,
    };
    a.write_all(&frame_attack::<13>(Opcode::Attack, alvos, 702))
        .expect("AttackFull");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::Attack.wire());
    assert_eq!(pacote.len(), Attack::<13>::WIRE_LEN);
    let resposta = Attack::<13>::decode_checked(&pacote).expect("AttackFull");
    assert_eq!(resposta.dam[0].target_id, 12);
    assert!((4..=5).contains(&resposta.dam[0].damage));
    assert!(resposta.dam[1..].iter().all(|alvo| alvo.damage == 0));
}
