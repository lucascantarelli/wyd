use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_movimento::{
    aguardar_saida, frame_action, frame_action_sem_corpo, PresencaFalsa,
};
use super::testes_selecao::{personagem, servidor_com_presenca};

#[test]
fn selecao_entra_no_mundo_e_action_responde_com_tick_e_posicao() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode_cnf, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    let (opcode_mob, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());
    assert_eq!(
        *presenca.entradas.lock().expect("entradas"),
        vec![(11, 33, Ponto::novo(4, 5))],
        "seleção cria a entidade com a posição inicial"
    );

    stream
        .write_all(&frame_action(4, 5, 9, 8, 77))
        .expect("Action");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    assert_eq!(pacote.len(), Action::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho da resposta");
    assert_eq!(cabecalho.id, 30000, "resposta de cena");
    assert_eq!(cabecalho.client_tick, 77, "ClientTick ecoado");
    let resposta = Action::decode_checked(&pacote).expect("Action de resposta");
    assert_eq!((resposta.pos_x, resposta.pos_y), (9, 8));
    assert_eq!((resposta.target_x, resposta.target_y), (9, 8));
    assert_eq!(
        resposta.speed, 2,
        "speed 4 do cliente é limitado ao attack_run 82 do personagem"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 2)],
        "a velocidade efetiva do servidor chega à presença no mundo"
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
fn action_usa_attack_run_acima_do_speed_do_cliente() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    escolhido.current_score.attack_run = 6;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    for opcode in [Opcode::CNFCharacterLogin, Opcode::CreateMob, Opcode::PKInfo] {
        assert_eq!(ler_resposta(&mut stream).0, opcode.wire());
    }

    stream
        .write_all(&frame_action(4, 5, 9, 8, 77))
        .expect("Action");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let resposta = Action::decode_checked(&pacote).expect("Action de resposta");
    assert_eq!(
        resposta.speed, 6,
        "servidor usa o attack_run, não o speed 4"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 6)]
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
fn action_invalido_e_movimento_recusado_nao_respondem_e_sessao_continua() {
    let presenca = Arc::new(PresencaFalsa {
        recusar_movimento: true,
        ..PresencaFalsa::default()
    });
    let escolhido = personagem(3, "Caçadora", 33);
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
        .write_all(&frame_action_sem_corpo())
        .expect("Action inválido");
    stream
        .write_all(&frame_action(0, 0, 9, 8, 78))
        .expect("Action recusado");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "falhas de Action não emitem resposta"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 2)],
        "corpo inválido não chega ao mundo"
    );
    assert_eq!(
        presenca.entradas.lock().expect("entradas").len(),
        1,
        "CharacterLogin repetido não reentra no mundo"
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
