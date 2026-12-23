use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Barrier};

use wyd_protocol::payload::{CreateMob, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::concorrencia_comum::{esperar_resposta_propria, sem_quadro};
use super::passo::frame_action;
use super::repo::servidor_com_cinco_clientes;
use super::{abrir, selecionar};

const MOVENTE_A: u16 = 11;
const MOVENTE_B: u16 = 12;
const OBSERVADOR_C: u16 = 13;
const OBSERVADOR_D: u16 = 14;
const PERTO_C: (i16, i16) = (2115, 2100);
const PERTO_D: (i16, i16) = (2119, 2100);
const PASSOS: usize = 6;
const TOTAL_OBSERVADOR: usize = 2 + 2 * PASSOS * 2;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Contagem {
    create: usize,
    action: usize,
    remove: usize,
    pk_info: usize,
}

fn mover_em_alternancia(
    mut stream: TcpStream,
    pos_inicial: (i16, i16),
    primeiro_destino: (i16, i16),
    tick_base: u32,
    barreira: Arc<Barrier>,
    nome: &'static str,
) -> TcpStream {
    barreira.wait();
    let mut pos = pos_inicial;
    let mut destino = primeiro_destino;
    for passo in 0..PASSOS {
        let velocidade = i32::from((destino.0 - pos.0).abs().max((destino.1 - pos.1).abs()));
        stream
            .write_all(&frame_action(
                pos,
                destino,
                velocidade,
                tick_base + passo as u32,
            ))
            .unwrap_or_else(|erro| panic!("{nome}: escrita do Action: {erro}"));
        let resposta = esperar_resposta_propria(&mut stream);
        assert_eq!(
            (resposta.pos_x, resposta.pos_y),
            destino,
            "{nome}: resposta do passo na posição de destino"
        );
        pos = destino;
        destino = if destino == PERTO_C { PERTO_D } else { PERTO_C };
    }
    stream
}

fn ler_observador(
    mut stream: TcpStream,
    id_observador: u16,
    final_esperado: [bool; 2],
) -> (TcpStream, [Contagem; 2]) {
    let ids = [MOVENTE_A, MOVENTE_B];
    let mut visivel = [false, false];
    let mut contas = [Contagem::default(); 2];
    for _ in 0..TOTAL_OBSERVADOR {
        let (opcode, pacote) = ler_resposta(&mut stream);
        if opcode == Opcode::CreateMob.wire() {
            let cabecalho = Header::decode(&pacote).expect("cabeçalho CreateMob");
            assert_eq!(cabecalho.id, 30000, "CreateMob de cena");
            let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
            assert_eq!(mob.create_type, CreateMob::CREATE_NORMAL);
            let indice = ids
                .iter()
                .position(|id| *id == mob.mob_id)
                .unwrap_or_else(|| {
                    panic!(
                        "CreateMob inesperado no observador {id_observador}: mob {}",
                        mob.mob_id
                    )
                });
            assert!(
                !visivel[indice],
                "CreateMob duplicado de {} no observador {id_observador}",
                mob.mob_id
            );
            visivel[indice] = true;
            contas[indice].create += 1;
        } else if opcode == Opcode::Action.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho Action").id;
            let indice = ids.iter().position(|item| *item == id).unwrap_or_else(|| {
                panic!("Action inesperado no observador {id_observador}: id {id}")
            });
            assert!(
                visivel[indice],
                "Action de {id} antes do CreateMob no observador {id_observador}"
            );
            contas[indice].action += 1;
        } else if opcode == Opcode::RemoveMob.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho RemoveMob").id;
            let indice = ids.iter().position(|item| *item == id).unwrap_or_else(|| {
                panic!("RemoveMob inesperado no observador {id_observador}: id {id}")
            });
            assert!(
                visivel[indice],
                "RemoveMob de {id} sem CreateMob no observador {id_observador}"
            );
            let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
            assert_eq!(remove.remove_type, RemoveMob::OUT_OF_VIEW);
            visivel[indice] = false;
            contas[indice].remove += 1;
        } else if opcode == Opcode::PKInfo.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho PKInfo").id;
            let indice = ids.iter().position(|item| *item == id).unwrap_or_else(|| {
                panic!("PKInfo inesperado no observador {id_observador}: id {id}")
            });
            assert!(
                visivel[indice],
                "PKInfo de {id} antes do CreateMob no observador {id_observador}"
            );
            let info = PKInfo::decode_checked(&pacote).expect("PKInfo");
            assert_eq!(info.parm, PKInfo::NORMAL);
            contas[indice].pk_info += 1;
        } else {
            panic!("quadro inesperado no observador {id_observador}: opcode {opcode:#06x}");
        }
    }
    assert_eq!(
        visivel, final_esperado,
        "estado final no observador {id_observador}"
    );
    sem_quadro(&mut stream, "observador da alternância");
    (stream, contas)
}

#[test]
fn dois_movimentos_simultaneos_entregam_create_action_e_remove_por_observador() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut observador_c = abrir(&bind, "teste03");
    let mut observador_d = abrir(&bind, "teste04");
    let mut movente_a = abrir(&bind, "teste01");
    let mut movente_b = abrir(&bind, "teste02");
    selecionar(&mut observador_c);
    selecionar(&mut observador_d);
    selecionar(&mut movente_a);
    selecionar(&mut movente_b);

    let thread_c =
        std::thread::spawn(move || ler_observador(observador_c, OBSERVADOR_C, [true, false]));
    let thread_d =
        std::thread::spawn(move || ler_observador(observador_d, OBSERVADOR_D, [false, true]));
    let barreira = Arc::new(Barrier::new(2));
    let barreira_a = Arc::clone(&barreira);
    let thread_a = std::thread::spawn(move || {
        mover_em_alternancia(movente_a, (2116, 2100), PERTO_D, 100, barreira_a, "A")
    });
    let barreira_b = Arc::clone(&barreira);
    let thread_b = std::thread::spawn(move || {
        mover_em_alternancia(movente_b, (2120, 2100), PERTO_C, 200, barreira_b, "B")
    });

    let movente_a = thread_a.join().expect("thread do movente A");
    let movente_b = thread_b.join().expect("thread do movente B");
    let (observador_c, contas_c) = thread_c.join().expect("thread do observador C");
    let (observador_d, contas_d) = thread_d.join().expect("thread do observador D");

    assert_eq!(
        contas_c[0],
        Contagem {
            create: 4,
            action: 6,
            remove: 3,
            pk_info: 1
        }
    );
    assert_eq!(
        contas_c[1],
        Contagem {
            create: 3,
            action: 6,
            remove: 3,
            pk_info: 0
        }
    );
    assert_eq!(
        contas_d[0],
        Contagem {
            create: 3,
            action: 6,
            remove: 3,
            pk_info: 0
        }
    );
    assert_eq!(
        contas_d[1],
        Contagem {
            create: 4,
            action: 6,
            remove: 3,
            pk_info: 1
        }
    );
    drop((movente_a, movente_b, observador_c, observador_d));
}
