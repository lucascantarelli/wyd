use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use super::*;
use crate::adaptador::saida::postgres::SessaoPostgres;
use crate::dominio::canal::Canal;
use crate::porta::mundo::PresencaNoMundo;

fn presenca() -> (PresencaDoCanal, CheckpointPostgres) {
    let sessao =
        Arc::new(SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd").expect("pool preguiçoso"));
    let checkpoint = CheckpointPostgres::nova(sessao);
    let motor =
        MotorDoCanal::com_persistencia(&Canal::novo(1, 1).expect("canal"), checkpoint.clone());
    let presenca = PresencaDoCanal::nova(motor, checkpoint.clone());
    (presenca, checkpoint)
}

#[test]
fn ultima_cidade_persistida_ignora_noatum_e_id_invalido() {
    let (presenca, checkpoint) = presenca();
    let sessao = SessionId::novo(12);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(0, 0),
        )
        .expect("entrar no mundo");
    assert_eq!(presenca.ultima_cidade(sessao), None);

    presenca.registrar_ultima_cidade(sessao, Some(4));
    assert_eq!(
        presenca.ultima_cidade(sessao),
        None,
        "Noatum não é cidade de nascimento"
    );
    assert_eq!(checkpoint.ultima_cidade(sessao), None);

    presenca.registrar_ultima_cidade(sessao, Some(3));
    assert_eq!(presenca.ultima_cidade(sessao), Some(3));
    assert_eq!(checkpoint.ultima_cidade(sessao), Some(3));

    presenca.registrar_ultima_cidade(sessao, Some(5));
    assert_eq!(presenca.ultima_cidade(sessao), Some(3));
    presenca.registrar_ultima_cidade(sessao, None);
    assert_eq!(presenca.ultima_cidade(sessao), Some(3));

    presenca.sair(sessao);
    assert_eq!(checkpoint.ultima_cidade(sessao), None);
}
