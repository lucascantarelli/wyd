use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use super::*;
use crate::adaptador::saida::postgres::SessaoPostgres;
use crate::dominio::canal::Canal;
use crate::dominio::teleporte::Teleporte;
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
        .expect("mover no mapa real");
    assert_eq!(resultado, Ponto::novo(9, 9), "o passo anda no mapa real");
    assert_eq!(motor.ticks(), tick_antes + 1, "um passo avança um tick");
    assert!(motor.resumo().contains(":9,9:0,0;"), "{}", motor.resumo());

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
fn mover_com_velocidade_aplica_passo_e_avanca_tick() {
    let (presenca, motor, _checkpoint) = presenca();
    let sessao = SessionId::novo(6);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(5, 6),
        )
        .expect("entrar no mundo");
    let ticks = motor.ticks();

    let resultado = presenca
        .mover_com_velocidade(sessao, Ponto::novo(9, 9), 4)
        .expect("passo com velocidade");

    assert_eq!(
        resultado,
        Ponto::novo(9, 9),
        "o passo com velocidade anda no mapa real"
    );
    assert_eq!(motor.ticks(), ticks + 1, "um passo avança um tick");
    presenca.sair(sessao);
}

#[test]
fn teleportar_move_alem_do_passo_e_sem_avancar_tick() {
    let (presenca, motor, _checkpoint) = presenca();
    let sessao = SessionId::novo(10);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(2116, 2100),
        )
        .expect("entrar no mundo");
    let ticks = motor.ticks();

    let resultado = presenca
        .teleportar(sessao, Ponto::novo(1044, 1724))
        .expect("teleporte no mapa real");

    assert_eq!(
        resultado,
        Teleporte {
            origem: Ponto::novo(2116, 2100),
            destino: Ponto::novo(1044, 1724),
        }
    );
    assert_eq!(
        presenca.posicao(sessao).expect("posição após teleporte"),
        Ponto::novo(1044, 1724)
    );
    assert_eq!(motor.ticks(), ticks, "teleporte não avança tick");
    let erro = presenca
        .teleportar(sessao, Ponto::novo(4096, 0))
        .expect_err("destino fora do mapa real");
    assert!(erro.contains("fora da cena"), "{erro}");
    assert_eq!(
        presenca.posicao(sessao).expect("posição preservada"),
        Ponto::novo(1044, 1724)
    );
    presenca.sair(sessao);
}

#[test]
fn mover_recusa_deslocamento_que_estoura_i32_sem_avancar_tick() {
    let (presenca, motor, _checkpoint) = presenca();
    let sessao = SessionId::novo(9);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(i32::MIN, 0),
        )
        .expect("entrar no mundo");
    let ticks = motor.ticks();
    let erro = presenca
        .mover(sessao, Ponto::novo(i32::MAX, 0))
        .expect_err("deslocamento estoura i32");
    assert!(erro.contains("deslocamento x inválido"), "{erro}");
    assert_eq!(motor.ticks(), ticks, "passo inválido não avança a cena");
    presenca.sair(sessao);
    let erro = presenca
        .mover(sessao, Ponto::novo(0, 0))
        .expect_err("entidade removida");
    assert!(erro.contains("sem entidade no mundo"), "{erro}");
}

#[test]
fn passo_e_teleporte_aceitos_dentro_de_cidade_atualizam_ultima_cidade() {
    let (presenca, _motor, checkpoint) = presenca();
    let sessao = SessionId::novo(11);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(2086, 2093),
        )
        .expect("entrar em Armia");
    assert_eq!(checkpoint.ultima_cidade(sessao), None);
    presenca
        .mover_com_velocidade(sessao, Ponto::novo(2090, 2095), 4)
        .expect("passo dentro de Armia");
    assert_eq!(checkpoint.ultima_cidade(sessao), Some(0));
    presenca
        .mover(sessao, Ponto::novo(0, 0))
        .expect("passo para fora de cidade");
    assert_eq!(checkpoint.ultima_cidade(sessao), Some(0));
    presenca
        .teleportar(sessao, Ponto::novo(1044, 1724))
        .expect("teleporte para Noatum");
    assert_eq!(checkpoint.ultima_cidade(sessao), Some(4));
    assert!(presenca.mover(sessao, Ponto::novo(i32::MIN, 1724)).is_err());
    assert_eq!(
        checkpoint.ultima_cidade(sessao),
        Some(4),
        "passo recusado não muda a última cidade"
    );
    presenca.sair(sessao);
    assert_eq!(checkpoint.ultima_cidade(sessao), None);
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
    let (presenca, motor, checkpoint) = presenca();
    let sessao = SessionId::novo(8);
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(1, 2),
        )
        .expect("primeira entrada");
    let antigo = presenca
        .entidades
        .lock()
        .expect("entidades")
        .get(&sessao)
        .copied()
        .expect("entidade antiga");
    assert_eq!(checkpoint.total_alvos(), 1);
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
    assert_eq!(
        checkpoint.total_alvos(),
        1,
        "alvo antigo da sessão removido"
    );
    let atual = presenca
        .entidades
        .lock()
        .expect("entidades")
        .get(&sessao)
        .copied()
        .expect("entidade atual");
    assert_ne!(atual, antigo);
    presenca.sair(sessao);
    assert_eq!(
        checkpoint.total_alvos(),
        0,
        "saída limpa o alvo do checkpoint"
    );
    assert_eq!(checkpoint.gravadas_da_sessao(sessao), 0);
}

#[test]
fn sair_de_uma_sessao_preserva_alvo_e_movimento_da_outra() {
    let (presenca, motor, checkpoint) = presenca();
    let liberada = SessionId::novo(7);
    let ativa = SessionId::novo(8);
    presenca
        .entrar(
            liberada,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(1, 2),
        )
        .expect("entrar liberada");
    presenca
        .entrar(
            ativa,
            AccountId::novo(3),
            CharacterId::novo(4),
            Ponto::novo(3, 4),
        )
        .expect("entrar ativa");
    assert_eq!(checkpoint.total_alvos(), 2);

    presenca.sair(liberada);

    assert_eq!(
        checkpoint.total_alvos(),
        1,
        "alvo da sessão ativa permanece"
    );
    assert_eq!(checkpoint.gravadas_da_sessao(liberada), 0);
    presenca
        .mover(ativa, Ponto::novo(5, 6))
        .expect("sessão ativa continua no mundo");
    assert!(
        presenca.mover(liberada, Ponto::novo(0, 0)).is_err(),
        "sessão liberada saiu do mundo"
    );
    assert_eq!(checkpoint.gravadas_da_sessao(ativa), 0);

    presenca.sair(ativa);

    assert_eq!(checkpoint.total_alvos(), 0);
    assert!(
        motor.resumo().split("mundo=").nth(1) == Some(""),
        "saída da segunda sessão esvazia o mundo: {}",
        motor.resumo()
    );
}
