use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Barrier};

use wyd_protocol::payload::{Action, PKInfo, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::concorrencia_comum::{
    conferir_create_mobs, conferir_sequencia, esperar_resposta_propria, Estado,
};
use super::passo::frame_action;
use super::repo::{sem_quadro, servidor_com_cinco_clientes};
use super::{abrir, frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, selecionar};

struct Passo {
    pos: (i16, i16),
    destino: (i16, i16),
    velocidade: i32,
    tick: u32,
}

fn mover_com_passos(
    mut stream: TcpStream,
    passos: [Passo; 2],
    barreira: Arc<Barrier>,
    nome: &'static str,
) -> TcpStream {
    for passo in passos {
        barreira.wait();
        stream
            .write_all(&frame_action(
                passo.pos,
                passo.destino,
                passo.velocidade,
                passo.tick,
            ))
            .unwrap_or_else(|erro| panic!("{nome}: escrita do Action: {erro}"));
        let resposta = esperar_resposta_propria(&mut stream);
        assert_eq!(
            (resposta.pos_x, resposta.pos_y),
            passo.destino,
            "{nome}: resposta do passo na posição de destino"
        );
    }
    stream
}

fn esperar_action_teleporte(stream: &mut TcpStream) -> Action {
    loop {
        let (opcode, pacote) = ler_resposta(stream);
        if opcode != Opcode::Action.wire() {
            continue;
        }
        let cabecalho = Header::decode(&pacote).expect("cabeçalho Action");
        if cabecalho.id != 11 {
            continue;
        }
        let action = Action::decode_checked(&pacote).expect("Action do teleporte");
        assert_eq!(action.effect, 1, "teleporte com effect=1");
        assert_eq!((action.pos_x, action.pos_y), (2116, 2100));
        assert_eq!((action.target_x, action.target_y), (1044, 1724));
        return action;
    }
}

#[test]
fn dois_passos_simultaneos_entregam_create_action_e_remove_em_ordem() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut observador = abrir(&bind, "teste04");
    selecionar(&mut observador);
    let mut movente_a = abrir(&bind, "teste01");
    let mut movente_b = abrir(&bind, "teste03");
    selecionar(&mut movente_a);
    selecionar(&mut movente_b);

    let leitor = std::thread::spawn(move || {
        conferir_sequencia(
            &mut observador,
            &[11, 13],
            &[Estado::Fora, Estado::Fora],
            8,
            &[Estado::Removido, Estado::Removido],
            "observador dos dois passos",
        );
    });

    let barreira = Arc::new(Barrier::new(2));
    let barreira_a = Arc::clone(&barreira);
    let thread_a = std::thread::spawn(move || {
        mover_com_passos(
            movente_a,
            [
                Passo {
                    pos: (2116, 2100),
                    destino: (2128, 2100),
                    velocidade: 12,
                    tick: 100,
                },
                Passo {
                    pos: (2128, 2100),
                    destino: (2110, 2100),
                    velocidade: 18,
                    tick: 101,
                },
            ],
            barreira_a,
            "movente A",
        )
    });
    let barreira_b = Arc::clone(&barreira);
    let thread_b = std::thread::spawn(move || {
        mover_com_passos(
            movente_b,
            [
                Passo {
                    pos: (2101, 2100),
                    destino: (2120, 2100),
                    velocidade: 19,
                    tick: 200,
                },
                Passo {
                    pos: (2120, 2100),
                    destino: (2101, 2100),
                    velocidade: 19,
                    tick: 201,
                },
            ],
            barreira_b,
            "movente B",
        )
    });

    let movente_a = thread_a.join().expect("thread do movente A");
    let movente_b = thread_b.join().expect("thread do movente B");
    leitor.join().expect("thread do observador");
    drop((movente_a, movente_b));
}

#[test]
fn passo_concorrente_com_teleporte_mantem_create_action_remove_em_ordem() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut origem = abrir(&bind, "teste03");
    selecionar(&mut origem);
    origem
        .write_all(&frame_action((2101, 2100), (2118, 2100), 17, 10))
        .expect("posiciona observador da origem");
    let resposta = esperar_resposta_propria(&mut origem);
    assert_eq!((resposta.pos_x, resposta.pos_y), (2118, 2100));

    let mut teleporte = abrir(&bind, "teste01");
    selecionar(&mut teleporte);
    ler_create_mob(&mut teleporte, 13, (2118, 2100), b"Guerreiro");
    ler_pk_info(&mut teleporte, 13, PKInfo::NORMAL);
    ler_create_mob(&mut origem, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut origem, 11, PKInfo::NORMAL);

    let mut passo = abrir(&bind, "teste02");
    selecionar(&mut passo);
    conferir_create_mobs(
        &mut passo,
        vec![
            (13, (2118, 2100), &b"Guerreiro"[..]),
            (11, (2116, 2100), &b"Aprendiz"[..]),
        ],
        "observador do passo",
    );
    ler_create_mob(&mut origem, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut origem, 12, PKInfo::NORMAL);
    ler_create_mob(&mut teleporte, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut teleporte, 12, PKInfo::NORMAL);

    let mut destino = abrir(&bind, "teste05");
    selecionar(&mut destino);

    let thread_origem = std::thread::spawn(move || {
        conferir_sequencia(
            &mut origem,
            &[11, 12],
            &[Estado::Criado, Estado::Criado],
            4,
            &[Estado::Removido, Estado::Removido],
            "observador da origem",
        );
    });
    let thread_destino = std::thread::spawn(move || {
        ler_create_mob(&mut destino, 11, (1044, 1724), b"Aprendiz");
        let (_, action) = ler_action(&mut destino, 11);
        assert_eq!((action.pos_x, action.pos_y), (2116, 2100));
        assert_eq!((action.target_x, action.target_y), (1044, 1724));
        assert_eq!(action.effect, 1);
        assert_eq!(action.speed, 2);
        sem_quadro(&mut destino, "observador do destino");
        destino
    });

    let barreira = Arc::new(Barrier::new(2));
    let barreira_teleporte = Arc::clone(&barreira);
    let thread_teleporte = std::thread::spawn(move || {
        let mut stream = teleporte;
        barreira_teleporte.wait();
        stream
            .write_all(&frame_req_teleport(0, 91, 1))
            .expect("ReqTeleport");
        let _ = esperar_action_teleporte(&mut stream);
        stream
    });
    let barreira_passo = Arc::clone(&barreira);
    let thread_passo = std::thread::spawn(move || {
        let mut stream = passo;
        barreira_passo.wait();
        stream
            .write_all(&frame_action((2120, 2100), (2100, 2100), 20, 301))
            .expect("Action do passo");
        let resposta = esperar_resposta_propria(&mut stream);
        assert_eq!((resposta.pos_x, resposta.pos_y), (2100, 2100));
        stream
    });

    let teleporte = thread_teleporte.join().expect("thread do teleporte");
    let passo = thread_passo.join().expect("thread do passo");
    thread_origem.join().expect("thread da origem");
    let destino = thread_destino.join().expect("thread do destino");
    drop((teleporte, passo, destino));
}
