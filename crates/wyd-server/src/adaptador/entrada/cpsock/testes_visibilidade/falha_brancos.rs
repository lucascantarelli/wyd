use std::time::Duration;

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::PKInfo;

use super::super::testes::par_tcp;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::ler_pk_info;
use super::passo::acao;
use super::repo::{escritor, escritor_falho, sem_quadro};

fn personagem_em(nome: &str, x: i16, y: i16) -> wyd_core::modelo::personagem::PersonagemResumo {
    let mut p = personagem(3, nome, 33);
    p.pos_x = x;
    p.pos_y = y;
    p
}

fn resposta_falha() -> Result<(), super::super::Erro> {
    Err(super::super::Erro::Io(std::io::Error::new(
        std::io::ErrorKind::BrokenPipe,
        "resposta falha",
    )))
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

    central.mover_sem_resposta(SessionId::novo(11), &acao((100, 100), (116, 100), 2), 77);
    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (116, 100));

    central.mover_sem_resposta(SessionId::novo(11), &acao((116, 100), (100, 100), 2), 78);
    central.aguardar_fila(SessionId::novo(11));
    sem_quadro(&mut cliente_mover, "fila deveria estar vazia");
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

    central.mover_sem_resposta(SessionId::novo(11), &acao((100, 100), (116, 100), 2), 77);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(&mut cliente_observador, "fila deveria estar vazia");

    central.mover_sem_resposta(SessionId::novo(11), &acao((116, 100), (100, 100), 2), 78);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(&mut cliente_observador, "fila deveria estar vazia");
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
        &acao((100, 100), (105, 100), 2),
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
        &acao((100, 100), (110, 100), 2),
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
        &acao((100, 100), (116, 100), 2),
        77,
        resposta_falha,
    );
    assert!(erro.is_err());

    let mut copia = personagem_em("Aprendiz", 100, 100);
    central.ajustar_posicao(SessionId::novo(11), &mut copia);
    assert_eq!((copia.pos_x, copia.pos_y), (116, 100));
    central.aguardar_fila(SessionId::novo(12));
}
