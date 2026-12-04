//! Propriedade: qualquer seed gera relatório estável e vida não negativa.

use wyd_sim::scenario::{executar, hash_hex, Cenario};

#[test]
fn cem_seeds_sao_reproduziveis_e_nao_negativam_vida() {
    for seed in 1..=100 {
        let cenario = Cenario {
            seed,
            ..Cenario::referencia()
        };
        let a = executar(&cenario);
        let b = executar(&cenario);
        assert_eq!(hash_hex(a.hash), hash_hex(b.hash), "seed {seed}");
        assert!(a.rounds.iter().all(|round| round.vida <= 1_000));
        assert_eq!(a.rounds.len(), 12);
    }
}
