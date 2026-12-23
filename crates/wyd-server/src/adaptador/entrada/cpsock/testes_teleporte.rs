use std::io::Write;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, ReqTeleport, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_movimento::{aguardar_saida, PresencaFalsa};
use super::testes_selecao::{personagem, servidor_com_ponte, servidor_com_presenca};
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::mundo::PresencaNoMundo;

fn servidor_com_presenca_dev(
    personagens: Vec<PersonagemResumo>,
    presenca: Arc<dyn PresencaNoMundo>,
) -> (String, mpsc::Receiver<String>) {
    let (bind, _repo, rx) = servidor_com_ponte(
        personagens,
        Some(presenca),
        false,
        None,
        PonteDeTeleporte::DevOnly,
    );
    (bind, rx)
}

fn frame_req_teleport(parm: i32, tick: u32, key_word: u8) -> Vec<u8> {
    let req = ReqTeleport { parm };
    let mut frame = vec![0u8; ReqTeleport::WIRE_LEN];
    req.encode_into(&mut frame).expect("corpo ReqTeleport");
    Header {
        size: ReqTeleport::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::ReqTeleport.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ReqTeleport");
    encode_in_place(&mut frame, key_word).expect("ofuscação ReqTeleport");
    frame
}

#[test]
fn req_teleport_na_ponte_dev_move_imediato_e_responde_action() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2116;
    escolhido.pos_y = 2100;
    let (bind, liberacao) = servidor_com_presenca_dev(vec![escolhido], presenca.clone());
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
    stream
        .write_all(&frame_req_teleport(1234, 91, 9))
        .expect("ReqTeleport ida");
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
    let resposta = Action::decode_checked(&pacote).expect("Action de teleporte");
    assert_eq!((resposta.pos_x, resposta.pos_y), (2116, 2100));
    assert_eq!((resposta.target_x, resposta.target_y), (1044, 1724));
    assert_eq!(resposta.effect, 1);
    assert_eq!(resposta.speed, 2);
    assert_eq!(resposta.route, [0u8; 24]);

    stream
        .write_all(&frame_req_teleport(0, 92, 4))
        .expect("ReqTeleport volta");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let cabecalho = Header::decode(&pacote).expect("cabeçalho da volta");
    assert_eq!(cabecalho.key_word, 4);
    assert_eq!(cabecalho.id, 11);
    assert_ne!(cabecalho.client_tick, 92, "tick do servidor, não ecoado");
    let volta = Action::decode_checked(&pacote).expect("Action da volta");
    assert_eq!((volta.pos_x, volta.pos_y), (1044, 1724));
    assert_eq!((volta.target_x, volta.target_y), (2116, 2100));
    assert_eq!(volta.effect, 1);
    assert_eq!(volta.speed, 2);

    assert_eq!(
        *presenca.teleportes.lock().expect("teleportes"),
        vec![(11, Ponto::novo(1044, 1724)), (11, Ponto::novo(2116, 2100))],
        "a ponte dev-only aplica as duas rotas"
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
fn req_teleport_sem_ponte_dev_nao_responde_nem_move() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 2116;
    escolhido.pos_y = 2100;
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

    stream
        .write_all(&frame_req_teleport(0, 93, 0))
        .expect("ReqTeleport sem ponte");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "ReqTeleport sem ponte não emite resposta"
    );
    assert!(
        presenca.teleportes.lock().expect("teleportes").is_empty(),
        "ponte desligada não chama o motor"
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
fn req_teleport_fora_da_rota_na_ponte_dev_nao_responde_nem_move() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 10;
    escolhido.pos_y = 20;
    let (bind, liberacao) = servidor_com_presenca_dev(vec![escolhido], presenca.clone());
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

    stream
        .write_all(&frame_req_teleport(0, 94, 0))
        .expect("ReqTeleport fora da rota");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "origem sem rota não emite resposta"
    );
    assert!(
        presenca.teleportes.lock().expect("teleportes").is_empty(),
        "origem fora das rotas não chama o teleporte"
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
