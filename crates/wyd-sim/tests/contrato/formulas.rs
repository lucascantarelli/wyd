//! Contrato das fórmulas: fixture documentada, progressão e regeneração.
//!
//! O alvo roda pelo crate público, não por módulos internos; uma quebra de assinatura
//! pública reprova aqui.

use wyd_sim::accuracy::{hit_chance_bps, hits};
use wyd_sim::arithmetic::Bps;
use wyd_sim::damage::{damage_chain, fixture_250, STAT_SOURCE};
use wyd_sim::regen::{apply_to, per_tick, RegenAccumulator};
use wyd_sim::scenario::{executar, hash_hex, Cenario};
use wyd_sim::xp::{exp_to_next, grant_exp, ExpCurve, ExpTable, LevelState};

#[test]
fn dano_reproduz_o_golden_de_250_e_declara_fonte() {
    assert_eq!(damage_chain(&fixture_250()), 250);
    assert!(STAT_SOURCE.contains("deprecated/crates/wyd-sim"));
}

#[test]
fn progressao_usa_tabela_do_conteudo_e_retem_excedente() {
    let tabela = ExpCurve::new(vec![0, 100, 300]).expect("tabela válida");
    assert_eq!(tabela.max_level(), 3);
    let estado = grant_exp(LevelState::default(), 350, &tabela);
    assert_eq!(estado.level, 3);
    assert_eq!(estado.exp_into_level, 50);
    assert_eq!(exp_to_next(estado, &tabela), None);
}

#[test]
fn regeneracao_nao_perde_fracao() {
    let mut acc = RegenAccumulator::default();
    let total: u32 = (0..20)
        .map(|_| per_tick(7, 20, &mut acc).expect("cadência válida"))
        .sum();
    assert_eq!(total, 7);
    assert_eq!(apply_to(90, 100, 50), 100);
}

#[test]
fn acerto_respeita_metade_aberta() {
    let chance = hit_chance_bps(Bps::ZERO, Bps::from_percent(50));
    assert!(hits(4_999, chance));
    assert!(!hits(5_000, chance));
}

#[test]
fn relatorio_e_citavel_por_hash() {
    let a = executar(&Cenario::referencia());
    let b = executar(&Cenario::referencia());
    assert_eq!(hash_hex(a.hash), hash_hex(b.hash));
    assert!(a
        .texto
        .ends_with(&format!("vida_final={}\n", a.rounds.last().unwrap().vida)));
}
