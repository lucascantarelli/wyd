//! Loopback de `_MSG_ApplyBonus` tipo 2 (Skillmaster): aprendizado,
//! 8º slot com ouro, persistência no dublê e gate SOUL em Arch.

use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo, ScoreResumo, Tier};
use wyd_protocol::payload::{MessagePanel, WirePayload};
use wyd_protocol::wire::header::Header;

use super::super::testes::ler_resposta;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::bonus::{frame_bonus, ler_etc};
use super::repo::{sem_quadro, servidor_de_combate_com_cena, RegistroDeHp};
use super::suporte::{abrir, ler_update_score, selecionar};
use crate::dominio::skill_master::DadosDeSkillMaster;

fn base(nome: &str, id: u64, pos: (i16, i16)) -> PersonagemResumo {
    let mut r = personagem(3, nome, id);
    r.class = 0;
    r.level = 10;
    r.hp = 500;
    r.mp = 200;
    r.coin = 0;
    r.score_bonus = 0;
    r.special_bonus = 0;
    r.skill_bonus = 100;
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

fn dados(skill_index: i16, skill_point: i32) -> DadosDeSkillMaster {
    DadosDeSkillMaster {
        skill_index,
        skill_point,
        req_level: 0,
        req_str: 0,
        req_int: 0,
        req_dex: 0,
        req_con: 0,
    }
}

#[test]
fn tipo2_aprende_skill_persiste_mask_pontos_e_nao_cobra_ouro() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.coin = 7;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    comercio.definir_skill_master(5000, dados(0, 24));
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_bonus(2, 5000, 1000, 930))
        .expect("ApplyBonus tipo 2");
    let _score = ler_update_score(&mut stream, 11, 0);
    let etc = ler_etc(&mut stream);
    assert_eq!(etc.learn, 1, "bit 0 da máscara");
    assert_eq!(etc.skill_bonus, 76);
    assert_eq!(etc.coin, 7, "slot comum não cobra ouro");
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.learned_skill_mask, 1);
    assert_eq!(persistido.skill_bonus, 76);
    assert_eq!(persistido.coin, 7);
    sem_quadro(&mut stream, "tipo 2 sem quadro extra");
    drop(stream);
}

#[test]
fn tipo2_oitava_skill_exige_os_sete_bits_e_cobra_ouro() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.learned_skill_mask = 0x7F;
    a.coin = 50_000_000;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    comercio.definir_skill_master(5007, dados(7, 10));
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_bonus(2, 5007, 1000, 931))
        .expect("8ª skill");
    let _score = ler_update_score(&mut stream, 11, 0);
    let etc = ler_etc(&mut stream);
    assert_eq!(etc.learn, 0xFF);
    assert_eq!(etc.skill_bonus, 90);
    assert_eq!(etc.coin, 0);
    let persistido = comercio
        .personagem_persistido(33)
        .expect("personagem persistido");
    assert_eq!(persistido.learned_skill_mask, 0xFF);
    assert_eq!(persistido.coin, 0);
    drop(stream);
}

fn ler_painel(stream: &mut TcpStream) -> (Header, Vec<u8>) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(
        opcode,
        wyd_protocol::wire::opcode::Opcode::MessagePanel.wire()
    );
    let cabecalho = Header::decode(&pacote).expect("cabeçalho MessagePanel");
    let painel = MessagePanel::decode_checked(&pacote).expect("MessagePanel");
    (cabecalho, wyd_protocol::nul_trimmed(&painel.text).to_vec())
}

#[test]
fn tipo2_recusa_ja_aprendida_envia_message_panel_legado_sem_gravar() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.learned_skill_mask = 1;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    comercio.definir_skill_master(5000, dados(0, 24));
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_bonus(2, 5000, 1000, 942))
        .expect("ApplyBonus já aprendida");
    let (cabecalho, texto) = ler_painel(&mut stream);
    assert_eq!(cabecalho.id, 0, "SendClientMessage usa ID 0");
    assert_eq!(
        texto,
        crate::dominio::encodacao::codificar_cp1252("Você já aprendeu essa habilidade.")
            .expect("CP1252")
    );
    assert!(
        comercio.personagem_persistido(33).is_none(),
        "recusa não pode gravar"
    );
    drop(stream);
}

#[test]
fn tipo2_soul_em_arch_recusa_sem_resposta_e_sessao_continua() {
    let mut a = base("Aprendiz", 33, (2116, 2100));
    a.tier = Tier::Arch;
    a.skill_bonus = 1000;
    a.coin = 50_000_000;
    a.special_bonus = 1;
    let b = base("Caçadora", 34, (2120, 2100));
    let hp: RegistroDeHp = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) =
        servidor_de_combate_com_cena(a, b, CatalogoDeHabilidades::default(), hp, cena);
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    stream
        .write_all(&frame_bonus(2, 5102, 1000, 940))
        .expect("SOUL em Arch");
    sem_quadro(&mut stream, "SOUL em Arch não responde");
    stream
        .set_nonblocking(false)
        .expect("volta ao modo bloqueante");
    assert!(
        comercio.personagem_persistido(33).is_none(),
        "recusa de SOUL não pode gravar"
    );

    stream
        .write_all(&frame_bonus(1, 1, 0, 941))
        .expect("sessão continua atendendo");
    let score = ler_update_score(&mut stream, 11, 0);
    assert_eq!(score.special[1], 1);
    let etc = ler_etc(&mut stream);
    assert_eq!(etc.special_bonus, 0);
    assert_eq!(
        comercio
            .personagem_persistido(33)
            .expect("tipo 1 persistiu")
            .learned_skill_mask,
        0,
        "skill 102 nunca entra na máscara de Arch"
    );
    drop(stream);
}
