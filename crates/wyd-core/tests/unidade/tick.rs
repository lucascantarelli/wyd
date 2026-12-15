//! Tick determinístico e ECS mínimo — `RF-CORE-001`/`RF-CORE-002` (`WYDCORE-F1`).
//!
//! O critério da fatia é reprodutibilidade: mesma semente e mesma cena produzem o mesmo
//! resumo em N execuções, e a sequência de um cenário fixo está congelada num teste de
//! regressão.

use wyd_core::entities::{Entidade, Ponto};
use wyd_core::scene::Cena;
use wyd_core::tick::Simulacao;

fn cena() -> Cena {
    Cena::nova("teste", 20, 20)
}

fn populada(semente: u64) -> Simulacao {
    let mut sim = Simulacao::nova(semente, cena());
    let mundo = sim.mundo_mut();
    mundo.spawn(Entidade {
        posicao: Ponto::novo(2, 3),
        deslocamento: Ponto::novo(1, 2),
        vida: 10,
    });
    mundo.spawn(Entidade {
        posicao: Ponto::novo(18, 19),
        deslocamento: Ponto::novo(4, 4),
        vida: 5,
    });
    mundo.spawn(Entidade {
        posicao: Ponto::novo(0, 0),
        deslocamento: Ponto::novo(-3, -3),
        vida: 1,
    });
    sim
}

#[test]
fn mesmo_seed_produz_o_mesmo_resumo_em_n_execucoes() {
    let mut resumos = Vec::new();
    for _ in 0..3 {
        let mut sim = populada(42);
        for _ in 0..50 {
            sim.avancar();
        }
        resumos.push(sim.resumo());
    }
    assert_eq!(resumos[0], resumos[1]);
    assert_eq!(resumos[1], resumos[2]);
}

#[test]
fn sementes_diferentes_mudam_o_resumo() {
    let mut a = populada(1);
    let mut b = populada(2);
    a.avancar();
    b.avancar();
    assert_ne!(a.resumo(), b.resumo());
}

#[test]
fn posicao_e_limitada_a_cena() {
    let mut sim = Simulacao::nova(7, Cena::nova("borda", 10, 10));
    let id = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(9, 9),
        deslocamento: Ponto::novo(5, 5),
        vida: 1,
    });
    sim.avancar();
    let entidade = sim.mundo().get(id).expect("entidade viva");
    assert_eq!(entidade.posicao, Ponto::novo(9, 9));

    let id = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(0, 0),
        deslocamento: Ponto::novo(-4, -4),
        vida: 1,
    });
    sim.avancar();
    let entidade = sim.mundo().get(id).expect("entidade viva");
    assert_eq!(entidade.posicao, Ponto::novo(0, 0));
}

#[test]
fn mundo_faz_crud_e_a_ordem_e_a_dos_identificadores() {
    let mut sim = Simulacao::nova(3, cena());
    let primeiro = sim.mundo_mut().spawn(Entidade::default());
    let segundo = sim.mundo_mut().spawn(Entidade::default());
    assert_eq!(sim.mundo().len(), 2);
    assert_eq!(sim.mundo().ids(), vec![primeiro, segundo]);
    assert!(sim.mundo().get(primeiro).is_some());

    assert!(sim.mundo_mut().despawn(primeiro));
    assert!(!sim.mundo_mut().despawn(primeiro));
    assert_eq!(sim.mundo().len(), 1);
    assert_eq!(sim.mundo().ids(), vec![segundo]);
}

#[test]
fn regressao_de_tick() {
    let mut sim = populada(42);
    for _ in 0..3 {
        sim.avancar();
    }
    assert_eq!(
        sim.resumo(),
        "tick=3;sorteio=142435135655313518;mundo=1:5,9:1,2;2:19,19:4,4;3:0,0:-3,-3;"
    );
}

#[test]
fn cena_vazia_e_semente_zero_sao_deterministicas() {
    let mut a = Simulacao::nova(0, Cena::nova("vazia", 0, 0));
    let mut b = Simulacao::nova(0, Cena::nova("vazia", 0, 0));
    for _ in 0..5 {
        assert_eq!(a.avancar(), a.tick());
        b.avancar();
    }
    assert_eq!(a.resumo(), b.resumo());
    assert!(a.mundo().is_empty());
    assert_eq!(a.tick(), 5);
}
