use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, CNFCharacterLogin, Restart, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_movimento::{aguardar_saida, frame_action, PresencaFalsa};
use super::testes_selecao::{personagem, servidor_com_ponte, servidor_com_presenca};
use crate::dominio::teleporte::PonteDeTeleporte;

fn frame_restart(tick: u32, key_word: u8) -> Vec<u8> {
    let mut frame = vec![0u8; Restart::WIRE_LEN];
    Restart.encode_into(&mut frame).expect("corpo Restart");
    Header {
        size: Restart::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::Restart.wire(),
        id: 329,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Restart");
    encode_in_place(&mut frame, key_word).expect("ofuscação Restart");
    frame
}

fn frame_restart_sem_corpo() -> Vec<u8> {
    let mut frame = vec![0u8; Restart::WIRE_LEN + 1];
    Header {
        size: (Restart::WIRE_LEN + 1) as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Restart.wire(),
        id: 1,
        client_tick: 5,
    }
    .encode(&mut frame)
    .expect("cabeçalho Restart inválido");
    encode_in_place(&mut frame, 0).expect("ofuscação Restart inválida");
    frame
}

#[test]
fn restart_reposiciona_no_spawn_da_ultima_cidade_e_responde_action() {
    let presenca = Arc::new(PresencaFalsa::default());
    presenca
        .ultima_cidade
        .lock()
        .expect("última cidade")
        .insert(11, 4);
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2100;
    escolhido.pos_y = 2040;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire()
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());

    let antes = super::teleporte::agora_ms();
    stream.write_all(&frame_restart(91, 9)).expect("Restart");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    assert_eq!(pacote.len(), Action::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho da resposta");
    assert_eq!(cabecalho.key_word, 9, "key_word do pedido é reusado");
    assert_eq!(cabecalho.id, 11, "ID do mob da sessão, como GetAction");
    assert!(
        (antes..=super::teleporte::agora_ms()).contains(&cabecalho.client_tick),
        "ClientTick do relógio do servidor"
    );
    let resposta = Action::decode_checked(&pacote).expect("Action de restart");
    assert_eq!((resposta.pos_x, resposta.pos_y), (2100, 2040));
    assert_eq!((resposta.target_x, resposta.target_y), (1050, 1706));
    assert_eq!(resposta.effect, 1);
    assert_eq!(resposta.speed, 2);
    assert_eq!(resposta.route, [0u8; 24]);
    assert_eq!(
        presenca.teleportes.lock().expect("teleportes").as_slice(),
        &[(11, Ponto::novo(1050, 1706))],
        "só o spawn da última cidade (Noatum) é aplicado"
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&11)
            .copied(),
        Some(Ponto::novo(1050, 1706))
    );

    stream
        .write_all(&frame_character_login(3, 1))
        .expect("sentinela de CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(
        opcode,
        Opcode::CNFCharacterLogin.wire(),
        "Restart emite apenas Action, sem frame extra"
    );
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNFCharacterLogin");
    assert_eq!((cnf.pos_x, cnf.pos_y), (1050, 1706));
    assert_eq!(cnf.mob.current_score.hp, 31_100, "HP não é alterado");
    assert_eq!(cnf.mob.current_score.level, 249, "score não é alterado");

    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    aguardar_saida(&presenca, 11);
}

#[test]
fn character_login_repetido_com_last_city_persistida_devolve_posicao_atual_da_cena() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2100;
    escolhido.pos_y = 2040;
    escolhido.last_city = Some(4);
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do primeiro login");
    assert_eq!(
        (cnf.pos_x, cnf.pos_y),
        (1050, 1706),
        "primeiro login usa o spawn da última cidade persistida"
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());

    stream
        .write_all(&frame_action(1050, 1706, 2100, 2040, 77))
        .expect("Action para o campo");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let resposta = Action::decode_checked(&pacote).expect("Action do passo");
    assert_eq!((resposta.pos_x, resposta.pos_y), (2100, 2040));

    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin repetido");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do repetido");
    assert_eq!(
        (cnf.pos_x, cnf.pos_y),
        (2100, 2040),
        "repetido devolve a posição atual da cena, não o spawn da última cidade"
    );

    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    aguardar_saida(&presenca, 11);
}

#[test]
fn login_semeia_ultima_cidade_persistida_e_restart_de_campo_volta_para_ela() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2100;
    escolhido.pos_y = 2040;
    escolhido.last_city = Some(4);
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire()
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());
    assert_eq!(
        presenca
            .ultima_cidade
            .lock()
            .expect("última cidade")
            .get(&11)
            .copied(),
        Some(4),
        "last_city persistida semeada na entrada, sem passo prévio"
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&11)
            .copied(),
        Some(Ponto::novo(1050, 1706)),
        "entrada já usa o spawn da última cidade"
    );

    stream
        .write_all(&frame_action(1050, 1706, 2100, 2040, 77))
        .expect("Action para o campo");
    assert_eq!(ler_resposta(&mut stream).0, Opcode::Action.wire());
    stream
        .write_all(&frame_restart(91, 9))
        .expect("Restart no campo");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let resposta = Action::decode_checked(&pacote).expect("Action de restart");
    assert_eq!((resposta.pos_x, resposta.pos_y), (2100, 2040));
    assert_eq!((resposta.target_x, resposta.target_y), (1050, 1706));
    assert_eq!(resposta.effect, 1);
    assert_eq!(
        presenca.teleportes.lock().expect("teleportes").as_slice(),
        &[(11, Ponto::novo(1050, 1706))]
    );

    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    aguardar_saida(&presenca, 11);
}

#[test]
fn restart_antes_da_selecao_e_com_corpo_invalido_nao_move_nem_responde() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    let (bind, _repo, liberacao) = servidor_com_ponte(
        vec![escolhido],
        Some(presenca.clone()),
        false,
        None,
        PonteDeTeleporte::Desligada,
    );
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_restart(92, 4))
        .expect("Restart antes da seleção");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin sentinela");
    let (opcode, _) = ler_resposta(&mut stream);
    assert_eq!(
        opcode,
        Opcode::CNFCharacterLogin.wire(),
        "Restart sem sessão não emite resposta"
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());

    stream
        .write_all(&frame_restart_sem_corpo())
        .expect("Restart com corpo inválido");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("sentinela depois do inválido");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "corpo inválido é tolerado sem resposta"
    );
    assert!(
        presenca.teleportes.lock().expect("teleportes").is_empty(),
        "nenhum estado foi movido"
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&11)
            .copied(),
        Some(Ponto::novo(4, 5)),
        "posição original preservada"
    );
    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    aguardar_saida(&presenca, 11);
}
