//! Contrato público de alvo, cena, morte e durabilidade (`C1`).
//!
//! A colisão por tiles ainda depende do catálogo de mapas no `wyd-db` (`LCORE-15`,
//! `H`); aqui a prova cobre o limite retangular da [`Cena`], o alcance de Chebyshev,
//! a durabilidade e o encerramento da IA por vida zero.

use wyd_core::ai::{passo, EstadoMob, Percepcao};
use wyd_core::combat::{AttackRules, Durability};
use wyd_core::entities::Ponto;
use wyd_core::scene::Cena;

#[test]
fn alvo_e_alcance_usam_chebyshev_na_fronteira() {
    let regras = AttackRules::new(2, 500).expect("alcance positivo");
    assert!(regras.in_range((0, 0), (2, 2)));
    assert!(!regras.in_range((0, 0), (2, 3)));
    assert!(regras.in_range((-2, -1), (-4, -3)));
    assert_eq!(regras.distance((-1, -1), (2, 3)), 4);
    assert_eq!(AttackRules::new(0, 500), None);
}

#[test]
fn cena_limita_bordas_e_dimensao_zero() {
    let cena = Cena::nova("mapa", 3, 2);
    assert!(cena.contem(Ponto::novo(0, 0)));
    assert!(cena.contem(Ponto::novo(2, 1)));
    assert!(!cena.contem(Ponto::novo(3, 1)));
    assert!(!cena.contem(Ponto::novo(-1, 0)));
    assert_eq!(cena.limitar(Ponto::novo(-5, 10)), Ponto::novo(0, 1));

    let vazia = Cena::nova("vazia", 0, 0);
    assert_eq!(vazia.limitar(Ponto::novo(5, 5)), Ponto::novo(0, 0));
    assert!(!vazia.contem(Ponto::novo(0, 0)));
}

#[test]
fn morte_zera_durabilidade_e_encerra_ia() {
    let item = Durability::new(10, 10).wear(10);
    assert!(!item.usable());
    assert_eq!(item.current(), 0);

    let morto = passo(
        EstadoMob::Atacando,
        Percepcao {
            vida: 0,
            distancia: 1,
            alcance: 2,
            alvo_vivo: true,
        },
    );
    assert_eq!(morto, EstadoMob::Morto);

    let sem_alvo = passo(
        EstadoMob::Atacando,
        Percepcao {
            vida: 10,
            distancia: 1,
            alcance: 2,
            alvo_vivo: false,
        },
    );
    assert_eq!(sem_alvo, EstadoMob::Ocioso);
}
