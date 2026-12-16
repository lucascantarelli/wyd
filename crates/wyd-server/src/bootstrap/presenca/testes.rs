use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use super::*;
use crate::adaptador::saida::postgres::SessaoPostgres;
use crate::dominio::canal::Canal;
use crate::porta::checkpoint::RelatorioDePosicoes;

fn presenca() -> (PresencaDoCanal, MotorDoCanal, CheckpointPostgres) {
    let sessao =
        Arc::new(SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd").expect("pool preguiçoso"));
    let checkpoint = CheckpointPostgres::nova(sessao);
    let motor =
        MotorDoCanal::com_persistencia(&Canal::novo(1, 1).expect("canal"), checkpoint.clone());
    let presenca = PresencaDoCanal::nova(motor.clone(), checkpoint.clone());
    (presenca, motor, checkpoint)
}

#[test]
fn entrar_move_com_tick_e_sair_remove_do_mundo() {
    let (presenca, motor, checkpoint) = presenca();
    let sessao = SessionId::novo(7);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(5, 6),
        )
        .expect("entrar no mundo");
    assert!(motor.resumo().contains(":5,6:"), "{}", motor.resumo());

    let tick_antes = motor.ticks();
    let resultado = presenca
        .mover(sessao, Ponto::novo(9, 9))
        .expect("mover com cena 0x0");
    assert_eq!(resultado, Ponto::novo(0, 0), "o core limita a cena 0x0");
    assert_eq!(motor.ticks(), tick_antes + 1, "um passo avança um tick");
    assert!(motor.resumo().contains(":0,0:0,0;"), "{}", motor.resumo());

    presenca.sair(sessao);
    assert_eq!(
        motor.resumo().split("mundo=").nth(1),
        Some(""),
        "saída remove a entidade do mundo compartilhado"
    );
    assert_eq!(checkpoint.gravadas_da_sessao(sessao), 0);
    assert!(
        motor.liberar_sessao().is_ok(),
        "mundo vazio não chama o checkpoint"
    );
}

#[test]
fn mover_sessao_sem_entidade_no_mundo_falha() {
    let (presenca, _motor, _checkpoint) = presenca();
    let erro = presenca
        .mover(SessionId::novo(99), Ponto::novo(1, 1))
        .expect_err("sessão sem presença");
    assert!(erro.contains("sem entidade no mundo"), "{erro}");
}

#[test]
fn entrar_duas_vezes_na_mesma_sessao_nao_deixa_entidade_orfa() {
    let (presenca, motor, _checkpoint) = presenca();
    let sessao = SessionId::novo(8);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(1, 2),
        )
        .expect("primeira entrada");
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(3, 4),
        )
        .expect("segunda entrada");
    assert!(
        motor.resumo().contains(":3,4:") && !motor.resumo().contains(":1,2:"),
        "{}",
        motor.resumo()
    );
}
