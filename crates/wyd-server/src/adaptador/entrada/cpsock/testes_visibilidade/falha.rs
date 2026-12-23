use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;
use wyd_protocol::payload::{PKInfo, RemoveMob};

use super::super::conexao::{Conexao, Escritor};
use super::super::leitura::Pedido;
use super::super::rede::RedeCpsock;
use super::super::testes::par_tcp;
use super::super::testes_movimento::PresencaFalsa;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::repo::sessoes_com_cinco_clientes;
use super::{frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob};
use crate::aplicacao::sessao_persistida::SessaoAberta;
use crate::dominio::canal_regras::{OrigemDoPapel, PapelDoCanal};
use crate::porta::mundo::PresencaNoMundo;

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

fn sessao_aberta() -> SessaoAberta {
    SessaoAberta {
        session_id: SessionId::novo(11),
        account_id: AccountId::novo(7),
        login: String::from("teste01"),
        slot_permitido: None,
        papel: PapelDoCanal::Normal,
        origem_papel: OrigemDoPapel::Banco,
    }
}

fn pedido_de_fio(frame: Vec<u8>) -> Pedido {
    let (mut cliente, servidor) = par_tcp();
    cliente.write_all(&frame).expect("frame de fio");
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let mut conexao = rede.conexao_de_std(servidor, &runtime).expect("conexão");
    super::super::leitura::ler_frame(&mut conexao).expect("ler frame")
}

fn preparar() -> (
    CentralDeCena,
    Escritor,
    crate::aplicacao::sessao_persistida::SessoesDoCanal,
    TcpStream,
) {
    let central = CentralDeCena::nova();
    let escritor_falho = escritor_falho();

    let mut mover = personagem(3, "Aprendiz", 33);
    mover.pos_x = 2116;
    mover.pos_y = 2100;
    central.registrar(SessionId::novo(11), escritor_falho.clone(), mover);

    let (mut cliente_observador, servidor_observador) = par_tcp();
    cliente_observador
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut observador = personagem(3, "Caçadora", 34);
    observador.pos_x = 2120;
    observador.pos_y = 2100;
    central.registrar(
        SessionId::novo(12),
        escritor(servidor_observador),
        observador,
    );
    ler_pk_info(&mut cliente_observador, 12, PKInfo::NORMAL);
    ler_create_mob(&mut cliente_observador, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut cliente_observador, 11, PKInfo::NORMAL);

    let presenca = Arc::new(PresencaFalsa::default());
    presenca
        .entrar(
            SessionId::novo(11),
            AccountId::novo(7),
            CharacterId::novo(33),
            Ponto::novo(2116, 2100),
        )
        .expect("entrada do movente");
    let sessoes = sessoes_com_cinco_clientes(presenca);
    (central, escritor_falho, sessoes, cliente_observador)
}

fn sem_quadro_depois_do_logout(
    central: &CentralDeCena,
    sessao: SessionId,
    observador: &mut TcpStream,
) {
    central.aguardar_fila(sessao);
    observador
        .set_nonblocking(true)
        .expect("modo não bloqueante");
    let mut byte = [0u8; 1];
    assert!(
        matches!(observador.read(&mut byte), Err(ref erro) if erro.kind() == ErrorKind::WouldBlock),
        "quem saiu da vista não recebe RemoveMob de logout"
    );
}

#[test]
fn selecao_com_escritor_falho_entrega_ao_observador_saudavel() {
    let central = CentralDeCena::nova();
    let mut presente = personagem(3, "Aprendiz", 33);
    presente.pos_x = 100;
    presente.pos_y = 100;
    central.registrar(SessionId::novo(11), escritor_falho(), presente.clone());

    let (mut cliente_observador, servidor_observador) = par_tcp();
    cliente_observador
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut observador = personagem(3, "Caçadora", 34);
    observador.pos_x = 100;
    observador.pos_y = 100;
    central.registrar(
        SessionId::novo(12),
        escritor(servidor_observador),
        observador,
    );
    ler_pk_info(&mut cliente_observador, 12, PKInfo::NORMAL);
    ler_create_mob(&mut cliente_observador, 11, (100, 100), b"Aprendiz");
    ler_pk_info(&mut cliente_observador, 11, PKInfo::NORMAL);

    let mut copia = presente;
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (100, 100));
}

#[test]
fn logout_com_escritor_falho_avisa_observador_saudavel() {
    let central = CentralDeCena::nova();
    let mut leaver = personagem(3, "Aprendiz", 33);
    leaver.pos_x = 100;
    leaver.pos_y = 100;
    central.registrar(SessionId::novo(1), escritor_falho(), leaver);
    let guarda = central.guardar(SessionId::novo(1));

    let mut falho = personagem(3, "Falho", 34);
    falho.pos_x = 84;
    falho.pos_y = 100;
    central.registrar(SessionId::novo(2), escritor_falho(), falho);

    let (mut cliente_observador, servidor_observador) = par_tcp();
    cliente_observador
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut observador = personagem(3, "Caçadora", 35);
    observador.pos_x = 116;
    observador.pos_y = 100;
    central.registrar(
        SessionId::novo(3),
        escritor(servidor_observador),
        observador,
    );
    ler_pk_info(&mut cliente_observador, 3, PKInfo::NORMAL);
    ler_create_mob(&mut cliente_observador, 1, (100, 100), b"Aprendiz");
    ler_pk_info(&mut cliente_observador, 1, PKInfo::NORMAL);

    drop(guarda);
    ler_remove_mob(&mut cliente_observador, 1, RemoveMob::LOGOUT);
}

#[test]
fn passo_reconcilia_cena_quando_resposta_ao_proprio_mover_falha() {
    let (central, escritor_falho, sessoes, mut observador) = preparar();
    let aberta = sessao_aberta();
    let guarda = central.guardar(SessionId::novo(11));
    let pedido = pedido_de_fio(super::passo::frame_action(
        (2116, 2100),
        (2137, 2100),
        2,
        77,
    ));
    assert_eq!(
        pedido.opcode,
        Some(wyd_protocol::wire::opcode::Opcode::Action)
    );

    let erro = super::super::selecao::tratar_action(
        &escritor_falho,
        Some(&sessoes),
        Some(&aberta),
        &pedido,
        Some(&central),
    );
    assert!(erro.is_err(), "a resposta ao próprio passo falha");
    let mut movente = personagem(3, "Aprendiz", 33);
    central.ajustar_posicao(SessionId::novo(11), &mut movente);
    assert_eq!((movente.pos_x, movente.pos_y), (2137, 2100));

    let (_, action) = ler_action(&mut observador, 11);
    assert_eq!((action.pos_x, action.pos_y), (2137, 2100));
    assert_eq!((action.target_x, action.target_y), (2137, 2100));
    ler_remove_mob(&mut observador, 11, RemoveMob::OUT_OF_VIEW);

    drop(guarda);
    sem_quadro_depois_do_logout(&central, SessionId::novo(12), &mut observador);
}

#[test]
fn teleporte_reconcilia_cena_quando_resposta_ao_proprio_mover_falha() {
    let (central, escritor_falho, sessoes, mut observador) = preparar();
    let aberta = sessao_aberta();
    let guarda = central.guardar(SessionId::novo(11));
    let pedido = pedido_de_fio(frame_req_teleport(1234, 91, 9));
    assert_eq!(
        pedido.opcode,
        Some(wyd_protocol::wire::opcode::Opcode::ReqTeleport)
    );

    let erro = super::super::teleporte::tratar(
        &escritor_falho,
        Some(&sessoes),
        Some(&aberta),
        Some(3),
        &pedido,
        Some(&central),
    );
    assert!(erro.is_err(), "a resposta ao próprio teleporte falha");
    let mut movente = personagem(3, "Aprendiz", 33);
    central.ajustar_posicao(SessionId::novo(11), &mut movente);
    assert_eq!((movente.pos_x, movente.pos_y), (1044, 1724));

    let (_, action) = ler_action(&mut observador, 11);
    assert_eq!((action.pos_x, action.pos_y), (2116, 2100));
    assert_eq!((action.target_x, action.target_y), (1044, 1724));
    assert_eq!(action.effect, 1);
    ler_remove_mob(&mut observador, 11, RemoveMob::OUT_OF_VIEW);

    drop(guarda);
    sem_quadro_depois_do_logout(&central, SessionId::novo(12), &mut observador);
}
