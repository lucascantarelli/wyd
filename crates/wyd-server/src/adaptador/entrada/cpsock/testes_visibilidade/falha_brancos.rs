use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::id::SessionId;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;
use wyd_protocol::payload::{Action, PKInfo};

use super::super::conexao::{Conexao, Escritor};
use super::super::rede::RedeCpsock;
use super::super::testes::par_tcp;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::ler_pk_info;

fn escritor(stream: TcpStream) -> Escritor {
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let conexao = rede.conexao_de_std(stream, &runtime).expect("conexão");
    Conexao::nova(conexao, 0).escritor()
}

fn escritor_falho() -> Escritor {
    let (cliente, servidor) = par_tcp();
    let falho = escritor(servidor);
    falho.encerrar().expect("encerrar escritor falho");
    drop(cliente);
    falho
}

fn acao(pos: (i16, i16), alvo: (i16, i16)) -> Action {
    Action {
        pos_x: pos.0,
        pos_y: pos.1,
        effect: 0,
        speed: 2,
        route: [0u8; 24],
        target_x: alvo.0,
        target_y: alvo.1,
    }
}

fn personagem_em(nome: &str, x: i16, y: i16) -> wyd_core::modelo::personagem::PersonagemResumo {
    let mut p = personagem(3, nome, 33);
    p.pos_x = x;
    p.pos_y = y;
    p
}

fn resposta_falha() -> Result<(), super::super::Erro> {
    Err(super::super::Erro::Io(std::io::Error::new(
        ErrorKind::BrokenPipe,
        "resposta falha",
    )))
}

fn sem_quadro(stream: &mut TcpStream) {
    stream.set_nonblocking(true).expect("modo não bloqueante");
    let mut byte = [0u8; 1];
    assert!(
        matches!(stream.read(&mut byte), Err(ref erro) if erro.kind() == ErrorKind::WouldBlock),
        "fila deveria estar vazia"
    );
}

#[test]
fn create_mob_de_observador_invalido_nao_marca_visibilidade() {
    let central = CentralDeCena::nova();
    let (mut cliente_mover, servidor_mover) = par_tcp();
    cliente_mover
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    central.registrar(
        SessionId::novo(11),
        escritor(servidor_mover),
        personagem_em("Aprendiz", 100, 100),
    );
    ler_pk_info(&mut cliente_mover, 11, PKInfo::NORMAL);

    central.registrar(
        SessionId::novo(12),
        escritor_falho(),
        personagem_em("Inválido😀", 132, 100),
    );

    central.mover_sem_resposta(SessionId::novo(11), &acao((100, 100), (116, 100)), 77);
    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (116, 100));

    central.mover_sem_resposta(SessionId::novo(11), &acao((116, 100), (100, 100)), 78);
    central.aguardar_fila(SessionId::novo(11));
    sem_quadro(&mut cliente_mover);
}

#[test]
fn create_mob_de_mover_invalido_nao_marca_observador_visivel() {
    let central = CentralDeCena::nova();
    central.registrar(
        SessionId::novo(11),
        escritor_falho(),
        personagem_em("Aprendiz😀", 100, 100),
    );
    let (mut cliente_observador, servidor_observador) = par_tcp();
    cliente_observador
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    central.registrar(
        SessionId::novo(12),
        escritor(servidor_observador),
        personagem_em("Caçadora", 132, 100),
    );
    ler_pk_info(&mut cliente_observador, 12, PKInfo::NORMAL);

    central.mover_sem_resposta(SessionId::novo(11), &acao((100, 100), (116, 100)), 77);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(&mut cliente_observador);

    central.mover_sem_resposta(SessionId::novo(11), &acao((116, 100), (100, 100)), 78);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(&mut cliente_observador);
}

#[test]
fn falha_de_resposta_sem_delta_atualiza_posicao() {
    let central = CentralDeCena::nova();
    central.registrar(
        SessionId::novo(11),
        escritor_falho(),
        personagem_em("Aprendiz", 100, 100),
    );

    let erro = central.mover(
        SessionId::novo(11),
        &acao((100, 100), (105, 100)),
        77,
        resposta_falha,
    );
    assert!(erro.is_err());

    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (105, 100));
    central.aguardar_fila(SessionId::novo(11));
}

#[test]
fn falha_de_resposta_so_acao_atualiza_posicao() {
    let central = CentralDeCena::nova();
    central.registrar(
        SessionId::novo(11),
        escritor_falho(),
        personagem_em("Aprendiz", 100, 100),
    );
    central.registrar(
        SessionId::novo(12),
        escritor_falho(),
        personagem_em("Caçadora", 116, 100),
    );

    let erro = central.mover(
        SessionId::novo(11),
        &acao((100, 100), (110, 100)),
        77,
        resposta_falha,
    );
    assert!(erro.is_err());

    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (110, 100));
    central.aguardar_fila(SessionId::novo(12));
}

#[test]
fn falha_de_resposta_criar_e_acao_atualiza_posicao() {
    let central = CentralDeCena::nova();
    central.registrar(
        SessionId::novo(11),
        escritor_falho(),
        personagem_em("Aprendiz", 100, 100),
    );
    central.registrar(
        SessionId::novo(12),
        escritor_falho(),
        personagem_em("Caçadora", 132, 100),
    );

    let erro = central.mover(
        SessionId::novo(11),
        &acao((100, 100), (116, 100)),
        77,
        resposta_falha,
    );
    assert!(erro.is_err());

    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (116, 100));
    central.aguardar_fila(SessionId::novo(12));
}
