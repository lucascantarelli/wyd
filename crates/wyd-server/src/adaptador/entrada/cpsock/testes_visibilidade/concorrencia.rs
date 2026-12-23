use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::{Arc, Barrier};

use wyd_protocol::payload::{CreateMob, PKInfo, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::{frame_character_login, ler_resposta};
use super::concorrencia_comum::Observador;
use super::passo::frame_action;
use super::repo::{sem_quadro, servidor_com_cinco_clientes, servidor_com_dois_clientes};
use super::{abrir, ler_pk_info, selecionar};

const ID_MOVIDO: u16 = 11;
const ID_ENTRANTE: u16 = 12;
const POSICOES: [(i16, i16); 2] = [(2116, 2100), (2118, 2100)];

fn alvo(pos: (i16, i16)) -> (i16, i16) {
    if pos == POSICOES[0] {
        POSICOES[1]
    } else {
        POSICOES[0]
    }
}

#[derive(Default)]
struct EntregaDoRegistrar {
    create: bool,
    pk_info: bool,
}

impl EntregaDoRegistrar {
    fn completa(&self) -> bool {
        self.create && self.pk_info
    }
}

fn esperar_resposta_propria(
    stream: &mut TcpStream,
    id_observado: u16,
    entrega: &mut EntregaDoRegistrar,
) {
    let mut resposta = false;
    while !resposta || !entrega.completa() {
        let (opcode, pacote) = ler_resposta(stream);
        if opcode == Opcode::CreateMob.wire() {
            let mob = CreateMob::decode_checked(&pacote).expect("CreateMob do observador");
            if mob.mob_id == id_observado {
                assert!(!entrega.create, "CreateMob do observador duplicado");
                entrega.create = true;
            }
        } else if opcode == Opcode::PKInfo.wire() {
            assert_eq!(Header::decode(&pacote).expect("PKInfo").id, id_observado);
            assert!(entrega.create, "PKInfo do observador antes do CreateMob");
            assert!(!entrega.pk_info, "PKInfo do observador duplicado");
            let info = PKInfo::decode_checked(&pacote).expect("PKInfo");
            assert_eq!(info.parm, PKInfo::NORMAL);
            entrega.pk_info = true;
        } else {
            assert_eq!(
                opcode,
                Opcode::Action.wire(),
                "movente só recebe a própria resposta ou a entrega do observador"
            );
            assert_eq!(
                Header::decode(&pacote).expect("cabeçalho").id,
                30000,
                "resposta do passo usa HEADER.ID de cena"
            );
            assert!(!resposta, "resposta própria duplicada");
            resposta = true;
        }
    }
}

#[test]
fn selecao_passo_e_logout_concorrentes_entregam_create_action_e_remove_em_ordem() {
    let (bind, _presenca) = servidor_com_dois_clientes();
    let mut movido = abrir(&bind, "teste01");
    selecionar(&mut movido);
    let mut entrante = abrir(&bind, "teste02");
    let inicio = Arc::new(Barrier::new(2));
    let entrega = Arc::new(Barrier::new(2));

    let inicio_m = Arc::clone(&inicio);
    let entrega_m = Arc::clone(&entrega);
    let movido_thread = std::thread::spawn(move || {
        inicio_m.wait();
        let mut pos = POSICOES[0];
        let mut entrega_observada = EntregaDoRegistrar::default();
        let destino = alvo(pos);
        movido
            .write_all(&frame_action(pos, destino, 2, 100))
            .expect("Action inicial de M");
        esperar_resposta_propria(&mut movido, ID_ENTRANTE, &mut entrega_observada);
        pos = destino;
        entrega_m.wait();
        let destino = alvo(pos);
        movido
            .write_all(&frame_action(pos, destino, 2, 101))
            .expect("Action final de M");
        esperar_resposta_propria(&mut movido, ID_ENTRANTE, &mut entrega_observada);
        drop(movido);
        entrega_observada
    });

    inicio.wait();
    entrante
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin de S");
    let mut observador = Observador::novo();
    Observador::selecionar(&mut entrante, ID_ENTRANTE);
    while !observador.criou(ID_MOVIDO) || !observador.viu_pk_info(ID_MOVIDO) {
        observador.ler_quadro(&mut entrante, &[ID_MOVIDO], "observador S");
    }
    entrega.wait();
    let entrega_observada = movido_thread.join().expect("thread do movido");
    assert!(
        entrega_observada.completa(),
        "mover só seguiu depois da entrega de registrar ao movido"
    );
    observador.ler_ate_logout(&mut entrante, &[ID_MOVIDO], ID_MOVIDO, "observador S");
    assert!(observador.criou(ID_MOVIDO), "S não recebeu CreateMob de M");
    assert!(
        observador.viu_pk_info(ID_MOVIDO),
        "S não recebeu PKInfo de M na seleção"
    );
    assert!(
        observador.acoes(ID_MOVIDO) > 0,
        "S não recebeu Action de M antes do logout"
    );
    sem_quadro(
        &mut entrante,
        "observador S recebeu quadro extra depois do logout",
    );
    drop(entrante);
}

#[test]
fn selecao_passo_e_logout_de_tres_sessoes_concorrem_sem_inverter_ordem() {
    const OBSERVADOR: u16 = 11;
    const PASSO: u16 = 12;
    const SAIDA: u16 = 13;
    const PASSO_A: (i16, i16) = (2120, 2100);
    const PASSO_B: (i16, i16) = (2118, 2100);
    const PASSOS_APOS_ENTREGA: usize = 2;

    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut passo_cliente = abrir(&bind, "teste02");
    selecionar(&mut passo_cliente);
    let mut saida_cliente = abrir(&bind, "teste03");
    selecionar(&mut saida_cliente);
    let mut observador_cliente = abrir(&bind, "teste01");
    let inicio = Arc::new(Barrier::new(3));
    let entrega = Arc::new(Barrier::new(2));
    let (tx_pronta, rx_pronta) = mpsc::channel();
    let (tx_sair, rx_sair) = mpsc::channel();

    let inicio_passo = Arc::clone(&inicio);
    let entrega_passo = Arc::clone(&entrega);
    let passo_thread = std::thread::spawn(move || {
        inicio_passo.wait();
        let mut pos = PASSO_A;
        let mut tick = 200u32;
        let mut entrega_observada = EntregaDoRegistrar::default();
        let destino = if pos == PASSO_A { PASSO_B } else { PASSO_A };
        passo_cliente
            .write_all(&frame_action(pos, destino, 2, tick))
            .expect("Action inicial do passo");
        tick += 1;
        esperar_resposta_propria(&mut passo_cliente, OBSERVADOR, &mut entrega_observada);
        pos = destino;
        entrega_passo.wait();
        for _ in 0..PASSOS_APOS_ENTREGA {
            let destino = if pos == PASSO_A { PASSO_B } else { PASSO_A };
            passo_cliente
                .write_all(&frame_action(pos, destino, 2, tick))
                .expect("Action do passo");
            tick += 1;
            esperar_resposta_propria(&mut passo_cliente, OBSERVADOR, &mut entrega_observada);
            pos = destino;
        }
        assert!(
            entrega_observada.completa(),
            "passo só seguiu depois da entrega de registrar ao observador"
        );
        passo_cliente
    });

    let inicio_saida = Arc::clone(&inicio);
    let saida_thread = std::thread::spawn(move || {
        inicio_saida.wait();
        let (opcode, pacote) = ler_resposta(&mut saida_cliente);
        assert_eq!(
            opcode,
            Opcode::CreateMob.wire(),
            "saída só recebe CreateMob do observador"
        );
        let mob = CreateMob::decode_checked(&pacote).expect("CreateMob do observador na saída");
        assert_eq!(mob.mob_id, OBSERVADOR);
        ler_pk_info(&mut saida_cliente, OBSERVADOR, PKInfo::NORMAL);
        tx_pronta.send(()).expect("aviso de saída pronta");
        rx_sair.recv().expect("liberação da saída");
        drop(saida_cliente);
    });

    inicio.wait();
    observador_cliente
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin do observador");
    let mut observador = Observador::novo();
    Observador::selecionar(&mut observador_cliente, OBSERVADOR);
    let ids = [PASSO, SAIDA];
    while !observador.criou(PASSO)
        || !observador.viu_pk_info(PASSO)
        || !observador.criou(SAIDA)
        || !observador.viu_pk_info(SAIDA)
    {
        observador.ler_quadro(&mut observador_cliente, &ids, "observador");
    }
    entrega.wait();
    let passo_cliente = passo_thread.join().expect("thread do passo");
    rx_pronta.recv().expect("saída pronta");
    tx_sair.send(()).expect("libera a saída");
    saida_thread.join().expect("thread da saída");
    observador.ler_ate_logout(&mut observador_cliente, &ids, SAIDA, "observador");
    assert!(
        observador.criou(PASSO),
        "observador não recebeu CreateMob do passo"
    );
    assert!(
        observador.criou(SAIDA),
        "observador não recebeu CreateMob da saída"
    );
    assert!(
        observador.viu_pk_info(PASSO),
        "observador não recebeu PKInfo do passo"
    );
    assert!(
        observador.viu_pk_info(SAIDA),
        "observador não recebeu PKInfo da saída"
    );
    assert!(
        observador.acoes(PASSO) >= PASSOS_APOS_ENTREGA,
        "passo não drenou todos os Actions antes do logout"
    );
    sem_quadro(
        &mut observador_cliente,
        "observador recebeu quadro extra depois do logout da saída",
    );
    drop((observador_cliente, passo_cliente));
}
