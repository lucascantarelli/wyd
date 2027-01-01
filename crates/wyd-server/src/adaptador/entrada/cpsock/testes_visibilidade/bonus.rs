//! Loopback de `_MSG_ApplyBonus`: tipos 0 (atributos) e 1 (maestria),
//! persistência no dublê, ordem `UpdateEtc`/`UpdateScore`, multicast aos
//! observadores e sessão tolerante a corpo inválido/sem seleção/morto.

use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo, ScoreResumo};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{ApplyBonus, PKInfo, UpdateEtc, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::repo::{sem_quadro, servidor_de_combate_com_cena, RegistroDeHp};
use super::suporte::{abrir, ler_create_mob, ler_pk_info, ler_update_score, selecionar};

fn base(nome: &str, id: u64, pos: (i16, i16)) -> PersonagemResumo {
    let mut r = personagem(3, nome, id);
    r.class = 0;
    r.level = 10;
    r.hp = 500;
    r.mp = 200;
    r.score_bonus = 0;
    r.special_bonus = 0;
    r.learned_skill_mask = 0;
    r.pos_x = pos.0;
    r.pos_y = pos.1;
    r.base_score = ScoreResumo {
        level: 10,
        ac: 10,
        damage: 10,
        hp: 500,
        mp: 200,
        max_hp: 220,
        max_mp: 110,
        strength: 6,
        intelligence: 4,
        dexterity: 5,
        constitution: 6,
        ..ScoreResumo::default()
    };
    r.current_score = r.base_score;
    r.equip = [ItemResumo::VAZIO; 16];
    r.special = [0; 4];
    r
}

pub(super) fn frame_bonus(bonus_type: i16, detail: i16, target_id: u16, tick: u32) -> Vec<u8> {
    let corpo = ApplyBonus {
        bonus_type,
        detail,
        target_id,
    };
    let mut frame = vec![0u8; ApplyBonus::WIRE_LEN];
    corpo.encode_into(&mut frame).expect("corpo ApplyBonus");
    Header {
        size: ApplyBonus::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::ApplyBonus.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ApplyBonus");
    encode_in_place(&mut frame, 0).expect("ofuscação ApplyBonus");
    frame
}

fn frame_bonus_sem_corpo(tick: u32) -> Vec<u8> {
    let mut frame = vec![0u8; 12];
    Header {
        size: 12,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::ApplyBonus.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ApplyBonus sem corpo");
    encode_in_place(&mut frame, 0).expect("ofuscação ApplyBonus sem corpo");
    frame
}

pub(super) fn ler_etc(stream: &mut TcpStream) -> UpdateEtc {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateEtc.wire(), "UpdateEtc");
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho UpdateEtc");
    assert_eq!(cabecalho.id, 11);
    UpdateEtc::decode_checked(&pacote).expect("UpdateEtc")
}

#[test]
fn tipo0_persiste_e_multicast_score_aos_observadores() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.score_bonus = 1;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut stream_a = abrir(&bind, "teste01");
    selecionar(&mut stream_a);
    let mut stream_b = abrir(&bind, "teste02");
    selecionar(&mut stream_b);
    ler_create_mob(&mut stream_b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut stream_b, 11, PKInfo::NORMAL);
    ler_create_mob(&mut stream_a, 12, (2120, 2100), b"Ca\xE7adora");
    ler_pk_info(&mut stream_a, 12, PKInfo::NORMAL);

    stream_a
        .write_all(&frame_bonus(0, 0, 0, 921))
        .expect("ApplyBonus tipo 0");
    let etc = ler_etc(&mut stream_a);
    assert_eq!((etc.score_bonus, etc.learn), (0, 0));
    let score = ler_update_score(&mut stream_a, 11, 0);
    assert_eq!(score.strength, 7);
    let observado = ler_update_score(&mut stream_b, 11, 0);
    assert_eq!(observado.strength, 7);

    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.score_bonus, 0);
    assert_eq!(persistido.base_score.strength, 7);
    sem_quadro(&mut stream_a, "tipo 0 sem quadro extra");
    sem_quadro(&mut stream_b, "observador sem quadro extra");
    stream_a.set_nonblocking(false).expect("modo bloqueante");
    stream_b.set_nonblocking(false).expect("modo bloqueante");

    stream_a
        .write_all(&frame_bonus(0, 0, 0, 922))
        .expect("ApplyBonus sem pontos");
    let score = ler_update_score(&mut stream_a, 11, 0);
    assert_eq!(score.strength, 7);
    let _ = ler_update_score(&mut stream_b, 11, 0);
    sem_quadro(&mut stream_a, "sem pontos envia só UpdateScore");
    sem_quadro(
        &mut stream_b,
        "sem pontos envia só UpdateScore ao observador",
    );
    drop((stream_a, stream_b));
}

#[test]
fn tipo1_persiste_recusa_sem_gastar_e_tipo_desconhecido_ignora() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.special_bonus = 1;
    a.special[0] = 15;
    a.base_score.special[0] = 15;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_bonus(1, 0, 0, 920))
        .expect("maestria no teto do nível");
    sem_quadro(&mut stream, "recusa não responde");
    stream
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");

    stream
        .write_all(&frame_bonus(1, 1, 0, 921))
        .expect("ApplyBonus tipo 1");
    let score = ler_update_score(&mut stream, 11, 0);
    assert_eq!(score.special[1], 1);
    let etc = ler_etc(&mut stream);
    assert_eq!(etc.special_bonus, 0);
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.special[1], 1);
    assert_eq!(persistido.special_bonus, 0);

    stream
        .write_all(&frame_bonus(3, 5000, 1000, 922))
        .expect("tipo desconhecido");
    sem_quadro(&mut stream, "tipo desconhecido é ignorado sem resposta");
    stream
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");

    stream
        .write_all(&frame_bonus(1, 0, 0, 923))
        .expect("especial sem pontos");
    let etc = ler_etc(&mut stream);
    assert_eq!(etc.special_bonus, 0);
    sem_quadro(&mut stream, "sem pontos envia só UpdateEtc");
    drop(stream);
}

#[test]
fn corpo_invalido_sem_selecao_e_morto_nao_derrubam_a_sessao() {
    let a = base("Aprendiz", 33, (2116, 2100));
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, _comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut sem_selecao = abrir(&bind, "teste01");
    sem_selecao
        .write_all(&frame_bonus(0, 0, 0, 910))
        .expect("ApplyBonus sem seleção");
    sem_quadro(&mut sem_selecao, "sem seleção não responde");
    sem_selecao
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");
    selecionar(&mut sem_selecao);
    drop(sem_selecao);

    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.hp = 0;
    a.current_score.hp = 0;
    let mut b = base("Caçadora", 34, (2120, 2100));
    b.hp = 500;
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, _comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut morto = abrir(&bind, "teste01");
    selecionar(&mut morto);
    morto
        .write_all(&frame_bonus_sem_corpo(911))
        .expect("corpo inválido");
    sem_quadro(&mut morto, "corpo inválido não responde");
    morto
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");
    morto
        .write_all(&frame_bonus(0, 0, 0, 912))
        .expect("ApplyBonus morto");
    sem_quadro(&mut morto, "morto não responde");
    drop(morto);
}
