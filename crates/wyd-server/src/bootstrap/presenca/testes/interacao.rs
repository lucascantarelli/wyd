use super::super::*;
use super::suporte::presenca;
use crate::porta::checkpoint::RelatorioDePosicoes;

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
    assert_eq!(checkpoint.ultima_cidade(sessao), Some(0));
    assert!(presenca.mover(sessao, Ponto::novo(i32::MIN, 1724)).is_err());
    assert_eq!(
        checkpoint.ultima_cidade(sessao),
        Some(0),
        "passo recusado não muda a última cidade"
    );
    presenca.sair(sessao);
    assert_eq!(checkpoint.ultima_cidade(sessao), None);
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
