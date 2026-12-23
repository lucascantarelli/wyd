use std::io::Write;
use std::time::Duration;

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{PKInfo, RemoveMob};

use super::super::testes::par_tcp;
use super::super::testes_selecao::personagem;
use super::super::visibilidade::CentralDeCena;
use super::passo::{acao, frame_action};
use super::repo::{escritor, escritor_falho, sem_quadro, servidor_com_cinco_clientes};
use super::{abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, selecionar};

#[test]
fn movimento_seguido_de_logout_remove_o_observador() {
    let (bind, _presenca) = servidor_com_cinco_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    a.write_all(&frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action de A");
    let (_, action_a) = ler_action(&mut a, 30000);
    assert_eq!((action_a.pos_x, action_a.pos_y), (2118, 2100));
    let (_, action_b) = ler_action(&mut b, 11);
    assert_eq!((action_b.pos_x, action_b.pos_y), (2118, 2100));

    drop(a);
    ler_remove_mob(&mut b, 11, RemoveMob::LOGOUT);
    drop(b);
}

#[test]
fn logout_apos_mover_remove_apenas_visiveis_atuais() {
    let central = CentralDeCena::nova();
    let (cliente_a, servidor_a) = par_tcp();
    let mut a = personagem(3, "Aprendiz", 33);
    a.pos_x = 100;
    a.pos_y = 100;
    central.registrar(SessionId::novo(1), escritor(servidor_a), a);
    let guarda_a = central.guardar(SessionId::novo(1));

    let (mut cliente_b, servidor_b) = par_tcp();
    cliente_b
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut b = personagem(3, "Caçadora", 34);
    b.pos_x = 84;
    b.pos_y = 100;
    central.registrar(SessionId::novo(2), escritor(servidor_b), b);
    ler_pk_info(&mut cliente_b, 2, PKInfo::NORMAL);
    ler_create_mob(&mut cliente_b, 1, (100, 100), b"Aprendiz");
    ler_pk_info(&mut cliente_b, 1, PKInfo::NORMAL);

    let (mut cliente_c, servidor_c) = par_tcp();
    cliente_c
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut c = personagem(3, "Guerreiro", 35);
    c.pos_x = 132;
    c.pos_y = 100;
    central.registrar(SessionId::novo(3), escritor(servidor_c), c);
    ler_pk_info(&mut cliente_c, 3, PKInfo::NORMAL);

    let passo = acao((116, 100), (116, 100), 2);
    central.mover_sem_resposta(SessionId::novo(1), &passo, 77);

    let (_, action_b) = ler_action(&mut cliente_b, 1);
    assert_eq!((action_b.pos_x, action_b.pos_y), (116, 100));
    ler_remove_mob(&mut cliente_b, 1, RemoveMob::OUT_OF_VIEW);
    ler_create_mob(&mut cliente_c, 1, (116, 100), b"Aprendiz");
    let (_, action_c) = ler_action(&mut cliente_c, 1);
    assert_eq!((action_c.pos_x, action_c.pos_y), (116, 100));

    drop(guarda_a);
    ler_remove_mob(&mut cliente_c, 1, RemoveMob::LOGOUT);
    central.aguardar_fila(SessionId::novo(2));

    sem_quadro(
        &mut cliente_b,
        "quem saiu da vista não recebe RemoveMob de logout",
    );
    drop((cliente_a, cliente_b, cliente_c));
}

#[test]
fn registro_com_create_invalido_nao_marca_visibilidade_nem_avisa_logout() {
    let central = CentralDeCena::nova();
    let (mut cliente_observador, servidor_observador) = par_tcp();
    cliente_observador
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut observador = personagem(3, "Aprendiz", 33);
    observador.pos_x = 100;
    observador.pos_y = 100;
    central.registrar(
        SessionId::novo(11),
        escritor(servidor_observador),
        observador,
    );
    ler_pk_info(&mut cliente_observador, 11, PKInfo::NORMAL);

    let mut invalido = personagem(3, "Inválido😀", 34);
    invalido.pos_x = 100;
    invalido.pos_y = 100;
    central.registrar(SessionId::novo(12), escritor_falho(), invalido);
    let guarda = central.guardar(SessionId::novo(12));
    drop(guarda);
    central.aguardar_fila(SessionId::novo(11));
    sem_quadro(
        &mut cliente_observador,
        "observador não recebe frames nem logout de quem falhou no CreateMob",
    );
}

#[test]
fn logout_nao_avisa_quem_nao_recebeu_create_do_que_sai() {
    let central = CentralDeCena::nova();
    let mut invalido = personagem(3, "Inválido😀", 33);
    invalido.pos_x = 100;
    invalido.pos_y = 100;
    central.registrar(SessionId::novo(11), escritor_falho(), invalido);
    let guarda_saindo = central.guardar(SessionId::novo(11));

    let (mut cliente_entrante, servidor_entrante) = par_tcp();
    cliente_entrante
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut entrante = personagem(3, "Aprendiz", 34);
    entrante.pos_x = 100;
    entrante.pos_y = 100;
    central.registrar(SessionId::novo(12), escritor(servidor_entrante), entrante);
    ler_pk_info(&mut cliente_entrante, 12, PKInfo::NORMAL);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(
        &mut cliente_entrante,
        "entrante não recebe CreateMob nem logout de quem falhou no CreateMob",
    );

    drop(guarda_saindo);
    central.aguardar_fila(SessionId::novo(12));
    sem_quadro(
        &mut cliente_entrante,
        "logout de quem nunca foi visto não envia RemoveMob",
    );
}
