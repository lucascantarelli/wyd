use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Barrier};

use wyd_protocol::payload::{PKInfo, RemoveMob};

use super::concorrencia_comum::{conferir_create_mobs, esperar_resposta_propria};
use super::passo::frame_action;
use super::repo::{sem_quadro, servidor_com_cinco_clientes};
use super::{abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar};

const ENTRANTE_A: u16 = 11;
const ENTRANTE_B: u16 = 12;
const OBSERVADOR_A: u16 = 13;
const OBSERVADOR_B: u16 = 14;
const POS_OBS_A: (i16, i16) = (2118, 2100);
const POS_OBS_B: (i16, i16) = (2124, 2100);

fn conferir_action(stream: &mut TcpStream, id: u16, pos: (i16, i16)) {
    let (_, action) = ler_action(stream, id);
    assert_eq!((action.pos_x, action.pos_y), pos, "Action de {id}");
}

#[test]
fn duas_selecoes_simultaneas_entregam_create_action_e_remove_por_observador() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut obs_a = abrir(&bind, "teste03");
    let mut obs_b = abrir(&bind, "teste04");
    selecionar(&mut obs_a);
    obs_a
        .write_all(&frame_action((2101, 2100), POS_OBS_A, 17, 10))
        .expect("posiciona observador A");
    let resposta = esperar_resposta_propria(&mut obs_a);
    assert_eq!((resposta.pos_x, resposta.pos_y), POS_OBS_A);
    selecionar(&mut obs_b);
    ler_create_mob(&mut obs_b, OBSERVADOR_A, (2118, 2100), b"Guerreiro");
    ler_pk_info(&mut obs_b, OBSERVADOR_A, PKInfo::NORMAL);
    obs_b
        .write_all(&frame_action((2133, 2100), POS_OBS_B, 9, 11))
        .expect("posiciona observador B");
    let resposta = esperar_resposta_propria(&mut obs_b);
    assert_eq!((resposta.pos_x, resposta.pos_y), POS_OBS_B);
    ler_create_mob(&mut obs_a, OBSERVADOR_B, (2133, 2100), b"Feiticeira");
    ler_pk_info(&mut obs_a, OBSERVADOR_B, PKInfo::NORMAL);
    conferir_action(&mut obs_a, OBSERVADOR_B, POS_OBS_B);

    let entrante_a = abrir(&bind, "teste01");
    let entrante_b = abrir(&bind, "teste02");
    let barreira = Arc::new(Barrier::new(2));
    let barreira_a = Arc::clone(&barreira);
    let selecao_a = std::thread::spawn(move || {
        let mut stream = entrante_a;
        barreira_a.wait();
        selecionar(&mut stream);
        stream
    });
    let barreira_b = Arc::clone(&barreira);
    let selecao_b = std::thread::spawn(move || {
        let mut stream = entrante_b;
        barreira_b.wait();
        selecionar(&mut stream);
        stream
    });
    let mut entrante_a = selecao_a.join().expect("seleção do entrante A");
    let mut entrante_b = selecao_b.join().expect("seleção do entrante B");

    let esperados_observador = vec![
        (ENTRANTE_A, (2116, 2100), &b"Aprendiz"[..]),
        (ENTRANTE_B, (2120, 2100), &b"Ca\xe7adora"[..]),
    ];
    conferir_create_mobs(&mut obs_a, esperados_observador.clone(), "observador A");
    conferir_create_mobs(&mut obs_b, esperados_observador, "observador B");
    conferir_create_mobs(
        &mut entrante_a,
        vec![
            (OBSERVADOR_A, (2118, 2100), &b"Guerreiro"[..]),
            (OBSERVADOR_B, (2124, 2100), &b"Feiticeira"[..]),
            (ENTRANTE_B, (2120, 2100), &b"Ca\xe7adora"[..]),
        ],
        "entrante A",
    );
    conferir_create_mobs(
        &mut entrante_b,
        vec![
            (OBSERVADOR_A, (2118, 2100), &b"Guerreiro"[..]),
            (OBSERVADOR_B, (2124, 2100), &b"Feiticeira"[..]),
            (ENTRANTE_A, (2116, 2100), &b"Aprendiz"[..]),
        ],
        "entrante B",
    );

    entrante_a
        .write_all(&frame_action((2116, 2100), (2114, 2100), 2, 301))
        .expect("Action de A");
    let resposta = esperar_resposta_propria(&mut entrante_a);
    assert_eq!((resposta.pos_x, resposta.pos_y), (2114, 2100));
    conferir_action(&mut obs_a, ENTRANTE_A, (2114, 2100));
    conferir_action(&mut obs_b, ENTRANTE_A, (2114, 2100));
    entrante_b
        .write_all(&frame_action((2120, 2100), (2122, 2100), 2, 302))
        .expect("Action de B");
    let resposta = esperar_resposta_propria(&mut entrante_b);
    assert_eq!((resposta.pos_x, resposta.pos_y), (2122, 2100));
    conferir_action(&mut obs_a, ENTRANTE_B, (2122, 2100));
    conferir_action(&mut obs_b, ENTRANTE_B, (2122, 2100));

    drop(entrante_a);
    ler_remove_mob(&mut obs_a, ENTRANTE_A, RemoveMob::LOGOUT);
    ler_remove_mob(&mut obs_b, ENTRANTE_A, RemoveMob::LOGOUT);
    drop(entrante_b);
    ler_remove_mob(&mut obs_a, ENTRANTE_B, RemoveMob::LOGOUT);
    ler_remove_mob(&mut obs_b, ENTRANTE_B, RemoveMob::LOGOUT);
    sem_quadro(&mut obs_a, "observador A depois do logout");
    sem_quadro(&mut obs_b, "observador B depois do logout");
    drop((obs_a, obs_b));
}
