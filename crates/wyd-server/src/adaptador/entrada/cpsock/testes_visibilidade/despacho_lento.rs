//! Teto de despacho da visibilidade com observador sem leitura.
//!
//! O lock do mapa da cena cobre só o estado e o enfileiramento dos quadros; a escrita e o log
//! ficam na fila ordenada de cada destino. Se um observador não lê, o buffer TCP enche e a fila
//! dele bloqueia, mas outra sessão que precisa do lock e o observador saudável continuam
//! respondendo dentro de [`PRAZO_DESPACHO`].

use std::io::{ErrorKind, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use wyd_core::modelo::id::SessionId;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;
use wyd_protocol::payload::{PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::despacho::PRAZO_DESPACHO;
use super::super::rede::RedeCpsock;
use super::super::servidor::atender_com_rede;
use super::super::testes::{frame_character_login, frame_login, ler_resposta, par_tcp};
use super::super::testes_movimento::PresencaFalsa;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::repo::{contas_com_cinco_clientes, sessoes_com_cinco_clientes};
use super::{
    frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar,
};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::porta::contas::FonteContas;

const TETO_DO_TESTE: Duration = Duration::from_secs(15);

fn escritor(stream: TcpStream) -> super::super::conexao::Escritor {
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let conexao = rede.conexao_de_std(stream, &runtime).expect("conexão");
    super::super::conexao::Conexao::nova(conexao, 0).escritor()
}

fn ligar_cliente(
    contas: Arc<dyn FonteContas>,
    sessoes: Arc<SessoesDoCanal>,
    cena: Arc<CentralDeCena>,
) -> (TcpStream, TcpStream) {
    let (cliente, servidor) = par_tcp();
    let preenchimento = servidor.try_clone().expect("clone do servidor");
    std::thread::spawn(move || {
        let runtime = RuntimeTokio::novo().expect("runtime");
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let conexao = rede.conexao_de_std(servidor, &runtime).expect("conexão");
        let _ = atender_com_rede(
            conexao,
            contas.as_ref(),
            Some(sessoes.as_ref()),
            None,
            Some(cena.as_ref()),
        );
    });
    (cliente, preenchimento)
}

fn abrir_ligado(mut stream: TcpStream, conta: &str) -> TcpStream {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login(conta, "teste1234"))
        .expect("login");
    let (opcode, _) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    stream
}

fn preencher_ate_bloquear(mut servidor: TcpStream) {
    servidor
        .set_nonblocking(true)
        .expect("socket do observador lento não bloqueante");
    let bloco = vec![0u8; 64 * 1024];
    let mut total = 0usize;
    loop {
        match servidor.write(&bloco) {
            Ok(0) => panic!("observador lento fechou antes de encher o buffer"),
            Ok(escritos) => total += escritos,
            Err(erro) if erro.kind() == ErrorKind::WouldBlock => break,
            Err(erro) => panic!("preenchimento do observador lento: {erro}"),
        }
    }
    assert!(total > 0, "observador lento sem dados prefixados");
}

fn com_teto<T: Send + 'static>(nome: &str, trabalho: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(trabalho));
        let _ = tx.send(resultado);
    });
    match rx.recv_timeout(TETO_DO_TESTE) {
        Ok(Ok(resultado)) => resultado,
        Ok(Err(panico)) => std::panic::resume_unwind(panico),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("{nome} excedeu o teto de {TETO_DO_TESTE:?}")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("{nome} terminou sem resultado"),
    }
}

#[test]
fn observador_sem_leitura_nao_bloqueia_lock_global_nem_entrega_ao_saudavel() {
    com_teto("visibilidade lenta", || {
        let contas: Arc<dyn FonteContas> = contas_com_cinco_clientes();
        let presenca = Arc::new(PresencaFalsa::default());
        let sessoes = Arc::new(sessoes_com_cinco_clientes(presenca));
        let cena = Arc::new(CentralDeCena::nova());

        let (cliente_lento, preenchimento) =
            ligar_cliente(Arc::clone(&contas), Arc::clone(&sessoes), Arc::clone(&cena));
        let mut lento = abrir_ligado(cliente_lento, "teste05");
        selecionar(&mut lento);

        let (cliente_saudavel, _descarte_saudavel) =
            ligar_cliente(Arc::clone(&contas), Arc::clone(&sessoes), Arc::clone(&cena));
        let mut saudavel = abrir_ligado(cliente_saudavel, "teste02");
        selecionar(&mut saudavel);

        let (cliente_movente, _descarte_movente) =
            ligar_cliente(Arc::clone(&contas), Arc::clone(&sessoes), Arc::clone(&cena));
        let mut movente = abrir_ligado(cliente_movente, "teste01");
        selecionar(&mut movente);
        ler_create_mob(&mut movente, 12, (2120, 2100), b"Ca\xe7adora");
        ler_pk_info(&mut movente, 12, PKInfo::NORMAL);
        ler_create_mob(&mut saudavel, 11, (2116, 2100), b"Aprendiz");
        ler_pk_info(&mut saudavel, 11, PKInfo::NORMAL);

        preencher_ate_bloquear(preenchimento);

        let parar = Arc::new(AtomicBool::new(false));
        let parar_vitima = Arc::clone(&parar);
        let barreira = Arc::new(Barrier::new(2));
        let barreira_vitima = Arc::clone(&barreira);
        let cena_vitima = Arc::clone(&cena);
        let vitima = std::thread::spawn(move || {
            let mut personagem_local = personagem(3, "Aprendiz", 33);
            barreira_vitima.wait();
            let mut maior = Duration::ZERO;
            while !parar_vitima.load(Ordering::Relaxed) {
                let inicio = Instant::now();
                cena_vitima.ajustar_posicao(SessionId::novo(11), &mut personagem_local);
                maior = maior.max(inicio.elapsed());
                std::thread::yield_now();
            }
            maior
        });

        barreira.wait();
        let inicio = Instant::now();
        movente
            .write_all(&frame_req_teleport(0, 91, 1))
            .expect("ReqTeleport");
        let (_, action) = ler_action(&mut movente, 11);
        assert_eq!((action.pos_x, action.pos_y), (2116, 2100));
        assert_eq!((action.target_x, action.target_y), (1044, 1724));
        movente
            .write_all(&frame_character_login(3, 1))
            .expect("CharacterLogin repetido");
        ler_remove_mob(&mut movente, 12, RemoveMob::OUT_OF_VIEW);
        ler_create_mob(&mut movente, 15, (1044, 1724), b"Mago");
        ler_pk_info(&mut movente, 15, PKInfo::NORMAL);
        loop {
            let (opcode, pacote) = ler_resposta(&mut movente);
            if opcode == Opcode::CNFCharacterLogin.wire() {
                break;
            }
            assert_eq!(
                opcode,
                Opcode::RemoveMob.wire(),
                "quadro inesperado antes do CNF repetido"
            );
            assert_eq!(Header::decode(&pacote).expect("cabeçalho RemoveMob").id, 15);
            let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
            assert_eq!(remove.remove_type, RemoveMob::LOGOUT);
        }
        let entrega = inicio.elapsed();
        ler_action(&mut saudavel, 11);
        ler_remove_mob(&mut saudavel, 11, RemoveMob::OUT_OF_VIEW);
        let saudavel = inicio.elapsed();
        parar.store(true, Ordering::Relaxed);
        let bloqueio = vitima.join().expect("thread da vítima");

        assert!(
            entrega <= PRAZO_DESPACHO / 2,
            "entrega de visibilidade levou {entrega:?}, acima do teto {:?}",
            PRAZO_DESPACHO / 2
        );
        assert!(
            saudavel <= PRAZO_DESPACHO / 2,
            "observador saudável demorou {saudavel:?}, acima do teto {:?}",
            PRAZO_DESPACHO / 2
        );
        assert!(
            bloqueio <= PRAZO_DESPACHO / 4,
            "lock global ainda bloqueou a outra sessão: {bloqueio:?}"
        );
        drop((lento, saudavel, movente));
    });
}

#[test]
fn selecao_e_logout_com_observador_sem_leitura_entregam_ao_entrante() {
    com_teto("seleção e logout lentos", || {
        let cena = Arc::new(CentralDeCena::nova());
        let (cliente_lento, servidor_lento) = par_tcp();
        let preenchimento = servidor_lento.try_clone().expect("clone do observador");
        let mut lento = personagem(3, "Mago", 37);
        lento.pos_x = 1044;
        lento.pos_y = 1724;
        cena.registrar(SessionId::novo(15), escritor(servidor_lento), lento);
        preencher_ate_bloquear(preenchimento);

        let (mut cliente_entrante, servidor_entrante) = par_tcp();
        cliente_entrante
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let mut entrante = personagem(3, "Aprendiz", 33);
        entrante.pos_x = 1044;
        entrante.pos_y = 1724;
        let inicio = Instant::now();
        cena.registrar(SessionId::novo(11), escritor(servidor_entrante), entrante);
        let selecao = inicio.elapsed();
        ler_pk_info(&mut cliente_entrante, 11, PKInfo::NORMAL);
        ler_create_mob(&mut cliente_entrante, 15, (1044, 1724), b"Mago");
        ler_pk_info(&mut cliente_entrante, 15, PKInfo::NORMAL);

        let guarda = cena.guardar(SessionId::novo(11));
        let inicio = Instant::now();
        drop(guarda);
        let logout = inicio.elapsed();

        assert!(
            selecao <= PRAZO_DESPACHO / 2,
            "seleção com observador lento levou {selecao:?}"
        );
        assert!(
            logout <= PRAZO_DESPACHO / 2,
            "logout com observador lento levou {logout:?}"
        );
        drop((cliente_lento, cliente_entrante));
    });
}
