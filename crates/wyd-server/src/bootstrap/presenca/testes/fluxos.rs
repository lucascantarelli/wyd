use super::super::*;
use super::suporte::presenca;
use crate::porta::checkpoint::RelatorioDePosicoes;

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
fn mover_sessao_sem_entidade_no_mundo_falha() {
    let (presenca, _motor, _checkpoint) = presenca();
    let erro = presenca
        .mover(SessionId::novo(99), Ponto::novo(1, 1))
        .expect_err("sessão sem presença");
    assert!(erro.contains("sem entidade no mundo"), "{erro}");
}
