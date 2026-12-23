use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::decode_in_place;
use wyd_protocol::payload::{PKInfo, RemoveMob};
use wyd_protocol::wire::opcode::Opcode;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::testes::par_tcp;
use super::super::testes_movimento::PresencaFalsa;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::repo::{escritor, escritor_falho, sem_quadro, sessoes_com_cinco_clientes};
use super::{frame_req_teleport, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob};
use crate::aplicacao::sessao_persistida::SessaoAberta;
use crate::dominio::canal_regras::{OrigemDoPapel, PapelDoCanal};
use crate::porta::mundo::PresencaNoMundo;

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
    let mut pacote = super::passo::frame_action((2116, 2100), (2137, 2100), 2, 77);
    decode_in_place(&mut pacote).expect("desofuscar Action");
    let pedido = Pedido {
        key_word: 0,
        opcode: Some(Opcode::Action),
        pacote,
        client_tick: 77,
    };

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
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(
        &mut observador,
        "quem saiu da vista não recebe RemoveMob de logout",
    );
}

#[test]
fn teleporte_reconcilia_cena_quando_resposta_ao_proprio_mover_falha() {
    let (central, escritor_falho, sessoes, mut observador) = preparar();
    let aberta = sessao_aberta();
    let guarda = central.guardar(SessionId::novo(11));
    let mut pacote = frame_req_teleport(1234, 91, 9);
    decode_in_place(&mut pacote).expect("desofuscar ReqTeleport");
    let pedido = Pedido {
        key_word: 9,
        opcode: Some(Opcode::ReqTeleport),
        pacote,
        client_tick: 91,
    };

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
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(
        &mut observador,
        "quem saiu da vista não recebe RemoveMob de logout",
    );
}
