//! Testes do listener CPSock sob o perfil medido de `LNET-01` (`N3`).
//!
//! Cada recusa é provada pelo motivo estável no erro tipado e no contador por motivo
//! do `/metrics`, não apenas pelo fechamento do socket.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wyd_net::error::{Erro as ErroNet, MotivoDeRecusa};
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use super::listener::{aceitar_em_laco, campos_aceite_falhou, campos_aceite_recuperado, Aceitador};
use super::testes::{contas_de_teste, frame_login, frame_login_com, ler_resposta};
use super::{servir_listener_com_rede, RedeCpsock};
use crate::status::SONDA_UDP;

fn perfil_pequeno(
    por_ip: usize,
    total: usize,
    timeout_handshake_ms: u64,
    timeout_ocioso_ms: u64,
) -> PerfilDeRede {
    PerfilDeRede {
        max_conexoes_por_ip: por_ip,
        max_conexoes_por_shard: total,
        timeout_handshake_ms,
        timeout_ocioso_ms,
        ..PerfilDeRede::medido()
    }
}

fn subir(perfil: PerfilDeRede) -> (String, Arc<Metricas>) {
    let metricas = Arc::new(Metricas::novas());
    let rede = RedeCpsock::com_perfil(perfil, metricas.clone()).expect("perfil válido");
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let endereco = listener.local_addr().expect("endereço").to_string();
    let contas = contas_de_teste();
    std::thread::spawn(move || {
        let _ = servir_listener_com_rede(listener, contas, None, None, rede);
    });
    (endereco, metricas)
}

fn conectar(endereco: &str) -> TcpStream {
    let stream = TcpStream::connect(endereco).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream
}

fn espera_fim(mut stream: TcpStream) {
    let mut buf = [0u8; 1];
    match stream.read(&mut buf) {
        Ok(0) => {}
        Ok(_) => panic!("servidor deveria fechar a conexão"),
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
            ) => {}
        Err(erro) => panic!("leitura inesperada: {erro}"),
    }
}

fn abrir_login(endereco: &str) -> TcpStream {
    let mut stream = conectar(endereco);
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let (opcode, _) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    stream
}

fn espera_conexoes_abertas(metricas: &Metricas, esperadas: usize) {
    let marca = format!("wyd_net_connections_open {esperadas}");
    let prazo = Instant::now() + Duration::from_secs(5);
    while Instant::now() < prazo {
        if metricas.render().contains(&marca) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("esperava `{marca}`; métricas atuais: {}", metricas.render());
}

#[test]
fn listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp() {
    let (endereco, _metricas) = subir(perfil_pequeno(10, 10, 1_000, 10_000));
    let cliente = UdpSocket::bind("127.0.0.1:0").expect("udp");
    cliente
        .set_read_timeout(Some(Duration::from_millis(100)))
        .expect("timeout");
    let destino = endereco.parse().expect("endereço udp");
    let prazo = Instant::now() + Duration::from_secs(5);
    let mut resposta = [0u8; 4];
    let mut recebeu = false;
    while Instant::now() < prazo && !recebeu {
        cliente.send_to(&SONDA_UDP, destino).expect("envia sonda");
        if let Ok((n, origem)) = cliente.recv_from(&mut resposta) {
            assert_eq!(origem, destino);
            assert_eq!(&resposta[..n], &SONDA_UDP);
            recebeu = true;
        }
    }
    assert!(recebeu, "sem eco UDP em {endereco}");
}

#[test]
fn terceira_conexao_do_mesmo_ip_recusa_com_too_many_per_ip() {
    let (endereco, metricas) = subir(perfil_pequeno(2, 10, 1_000, 10_000));
    let _a = conectar(&endereco);
    let _b = conectar(&endereco);
    let terceira = conectar(&endereco);
    espera_fim(terceira);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 1);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"TooManyPerIp\"} 1"));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 0);
}

#[test]
fn capacidade_do_shard_recusa_com_too_many_total() {
    let (endereco, metricas) = subir(perfil_pequeno(10, 2, 1_000, 10_000));
    let _a = conectar(&endereco);
    let _b = conectar(&endereco);
    let terceira = conectar(&endereco);
    espera_fim(terceira);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"TooManyTotal\"} 1"));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 0);
}

fn encerrar_libera_vaga(por_ip: usize, total: usize, motivo: MotivoDeRecusa) {
    let (endereco, metricas) = subir(perfil_pequeno(por_ip, total, 1_000, 10_000));
    let primeira = abrir_login(&endereco);
    let recusada = conectar(&endereco);
    espera_fim(recusada);
    assert_eq!(metricas.recusas_por_motivo(motivo), 1);
    drop(primeira);
    espera_conexoes_abertas(&metricas, 0);
    let segunda = abrir_login(&endereco);
    assert_eq!(metricas.recusas_por_motivo(motivo), 1);
    espera_conexoes_abertas(&metricas, 1);
    drop(segunda);
}

#[test]
fn encerrar_conexao_libera_cota_por_ip_no_listener_real() {
    encerrar_libera_vaga(1, 10, MotivoDeRecusa::TooManyPerIp);
}

#[test]
fn encerrar_conexao_libera_vaga_total_no_listener_real() {
    encerrar_libera_vaga(10, 1, MotivoDeRecusa::TooManyTotal);
}

#[test]
fn handshake_sem_initcode_recusa_com_timeout_handshake() {
    let (endereco, metricas) = subir(perfil_pequeno(10, 10, 120, 10_000));
    let stream = conectar(&endereco);
    espera_fim(stream);
    assert_eq!(
        metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutHandshake),
        1
    );
    assert!(metricas.render().contains("wyd_net_timeouts_total 1"));
}

#[test]
fn sessao_autenticada_ociosa_recusa_com_timeout_idle() {
    let (endereco, metricas) = subir(perfil_pequeno(10, 10, 1_000, 120));
    let stream = abrir_login(&endereco);
    espera_fim(stream);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutIdle), 1);
    assert!(metricas.render().contains("wyd_net_timeouts_total 1"));
}

#[test]
fn taxa_excedida_recusa_com_rate_limited() {
    let perfil = PerfilDeRede {
        taxa_por_segundo: 1,
        rajada: 1,
        ..perfil_pequeno(10, 10, 1_000, 1_000)
    };
    let (endereco, metricas) = subir(perfil);
    let mut stream = abrir_login(&endereco);
    let quadro = frame_login_com(
        "teste01",
        "teste1234",
        i32::from(PROTOCOL_VERSION),
        Opcode::AlreadyPlaying.wire(),
    );
    stream.write_all(&quadro).expect("primeiro quadro");
    stream.write_all(&quadro).expect("segundo quadro");
    espera_fim(stream);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::RateLimited), 1);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"RateLimited\"} 1"));
}

struct AceitadorDeRoteiro {
    respostas: VecDeque<Result<(u32, SocketAddr), ErroNet>>,
}

impl Aceitador for AceitadorDeRoteiro {
    type Conexao = u32;

    async fn aceitar(&mut self) -> Result<(u32, SocketAddr), ErroNet> {
        self.respostas
            .pop_front()
            .expect("roteiro de aceite esgotado")
    }
}

fn erro_de_aceite() -> ErroNet {
    ErroNet::Io(std::io::Error::other("Too many open files"))
}

#[tokio::test]
async fn erro_persistente_de_aceite_espera_com_recuo_e_recupera() {
    let endereco: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let mut respostas = VecDeque::new();
    for _ in 0..7 {
        respostas.push_back(Err(erro_de_aceite()));
    }
    respostas.push_back(Ok((1, endereco)));
    respostas.push_back(Err(erro_de_aceite()));
    respostas.push_back(Ok((2, endereco)));
    let mut aceitador = AceitadorDeRoteiro { respostas };
    let pausas = Arc::new(Mutex::new(Vec::new()));
    let pausas_cb = Arc::clone(&pausas);
    let mut erros = Vec::new();
    let mut recuperacoes = Vec::new();
    let mut entregues = Vec::new();
    aceitar_em_laco(
        &mut aceitador,
        |conexao, _| {
            entregues.push(conexao);
            entregues.len() < 2
        },
        move |espera| {
            let pausas = Arc::clone(&pausas_cb);
            async move {
                pausas.lock().unwrap().push(espera);
            }
        },
        |erro, tentativa, espera| erros.push((erro.to_string(), tentativa, espera)),
        |falhas| recuperacoes.push(falhas),
    )
    .await;
    let pausas = pausas.lock().unwrap();
    let esperas: Vec<u128> = pausas.iter().map(|d| d.as_millis()).collect();
    assert_eq!(entregues, vec![1, 2]);
    assert_eq!(esperas, vec![50, 100, 200, 400, 800, 1000, 1000, 50]);
    assert_eq!(
        erros.iter().map(|(_, n, _)| *n).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5, 6, 7, 1]
    );
    assert!(erros
        .iter()
        .all(|(m, _, _)| m.contains("Too many open files")));
    assert_eq!(recuperacoes, vec![7, 1]);
    assert!(
        campos_aceite_falhou(&erro_de_aceite(), 7, Duration::from_secs(1)).contains(
            "result=accept_falhou motivo=E_IO: Too many open files tentativa=7 espera_ms=1000"
        )
    );
    assert_eq!(
        campos_aceite_recuperado(7),
        "result=accept_recuperado falhas=7"
    );
}

#[test]
fn erro_de_recusa_expoe_motivo_tipado() {
    let erro = super::Erro::Rede(wyd_net::error::Erro::Recusa {
        motivo: MotivoDeRecusa::TooManyPerIp,
        maximo: 10,
    });
    assert_eq!(erro.motivo_recusa(), Some(MotivoDeRecusa::TooManyPerIp));
    assert!(erro.to_string().contains("TooManyPerIp"));
    assert_eq!(
        super::Erro::Io(std::io::Error::other("x")).motivo_recusa(),
        None
    );
}
