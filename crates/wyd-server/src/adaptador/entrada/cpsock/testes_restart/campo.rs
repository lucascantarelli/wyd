use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, Restart, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{abrir_login, frame_character_login, frame_restart, ler_resposta};
use super::super::testes_movimento::{aguardar_saida, frame_action, PresencaFalsa};
use super::super::testes_selecao::{personagem, servidor_com_ponte, servidor_com_presenca};
use crate::dominio::teleporte::PonteDeTeleporte;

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
fn login_semeia_ultima_cidade_persistida_e_restart_de_campo_volta_para_ela() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2100;
    escolhido.pos_y = 2040;
    escolhido.last_city = Some(3);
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
        Some(3),
        "last_city persistida semeada na entrada, sem passo prévio"
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&11)
            .copied(),
        Some(Ponto::novo(3652, 3122)),
        "entrada já usa o spawn da última cidade de nascimento"
    );

    stream
        .write_all(&frame_action(3652, 3122, 3700, 3122, 77))
        .expect("Action para o campo");
    assert_eq!(ler_resposta(&mut stream).0, Opcode::Action.wire());
    stream
        .write_all(&frame_restart(91, 9))
        .expect("Restart no campo");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let resposta = Action::decode_checked(&pacote).expect("Action de restart");
    assert_eq!((resposta.pos_x, resposta.pos_y), (3700, 3122));
    assert_eq!((resposta.target_x, resposta.target_y), (3652, 3122));
    assert_eq!(resposta.effect, 1);
    assert_eq!(
        presenca.teleportes.lock().expect("teleportes").as_slice(),
        &[(11, Ponto::novo(3652, 3122))]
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
