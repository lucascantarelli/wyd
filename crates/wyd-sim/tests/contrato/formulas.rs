//! Contrato das fórmulas: fixture documentada, progressão e regeneração.
//!
//! O alvo roda pelo crate público, não por módulos internos; uma quebra de assinatura
//! pública reprova aqui.

use wyd_sim::accuracy::{hit_chance_bps, hits, HIT_SCALE};
use wyd_sim::arithmetic::{div_round, mul_bps, Bps};
use wyd_sim::damage::{
    attack_power, damage_after_absorb, damage_chain, effective_defense, fixture_250, DamageInput,
    STAT_SOURCE,
};
use wyd_sim::drop::{drops, SlotDivisor};
use wyd_sim::economy::{repasse, Dinheiro, SHARE_PADRAO_BPS};
use wyd_sim::hash::fnv1a;
use wyd_sim::movement::{deslocamento, TERRENO_NEUTRO_BPS};
use wyd_sim::regen::{apply_to, per_tick, RegenAccumulator};
use wyd_sim::scenario::{executar, hash_hex, Cenario};
use wyd_sim::version::{Versoes, CONTENT_VERSION, FORMULA_VERSION};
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
    assert_eq!(hash_hex(a.hash), "cf856b3680e44e50");
    assert!(a
        .texto
        .ends_with(&format!("vida_final={}\n", a.rounds.last().unwrap().vida)));
}

#[test]
fn versao_do_dado_e_fixa() {
    assert_eq!(FORMULA_VERSION, 1);
    assert_eq!(CONTENT_VERSION, 7);
    assert_eq!(
        Versoes::default().cabecalho(),
        "formula_version=1;content_version=7"
    );
}

#[test]
fn dano_cobre_zero_overflow_truncamento_e_resistencia() {
    assert_eq!(damage_chain(&DamageInput::new(0)), 0);
    assert_eq!(damage_after_absorb(0, 10), 0);
    assert_eq!(damage_after_absorb(10, 20), 0);
    assert_eq!(effective_defense(5, 10), 0);
    assert_eq!(attack_power(u32::MAX, 1, 1), u32::MAX);

    let grande = DamageInput {
        base: u32::MAX,
        ..DamageInput::new(0)
    };
    assert_eq!(damage_chain(&grande), u32::MAX);

    let truncado = DamageInput {
        base: 10,
        skill_bps: Bps::new(500),
        ..DamageInput::new(0)
    };
    assert_eq!(damage_chain(&truncado), 0);

    let resistente = DamageInput {
        base: 100,
        resist_bps: Bps::new(20_000),
        ..DamageInput::new(0)
    };
    assert_eq!(damage_chain(&resistente), 0);
}

#[test]
fn acerto_cobre_zero_limite_e_saturacao() {
    assert_eq!(hit_chance_bps(Bps::ZERO, Bps::ZERO).raw(), HIT_SCALE);
    assert_eq!(
        hit_chance_bps(Bps::from_percent(200), Bps::ZERO).raw(),
        HIT_SCALE
    );
    assert_eq!(hit_chance_bps(Bps::ZERO, Bps::from_percent(200)), Bps::ZERO);
    assert!(!hits(0, Bps::ZERO));
    assert!(hits(0, Bps::new(1)));
    assert!(hits(HIT_SCALE - 1, Bps::FULL));
    assert!(!hits(HIT_SCALE, Bps::FULL));
}

#[test]
fn drop_cobre_divisor_zero_um_e_maior_roll() {
    assert!(drops(SlotDivisor::new(0), u32::MAX));
    assert!(drops(SlotDivisor::new(1), u32::MAX));
    assert_eq!(SlotDivisor::new(900).raw(), 900);
    assert!(drops(SlotDivisor::new(u32::MAX), u32::MAX));
    assert!(!drops(SlotDivisor::new(u32::MAX), u32::MAX - 1));
}

#[test]
fn regen_cobre_zero_erro_overflow_e_teto() {
    let mut acc = RegenAccumulator::default();
    assert_eq!(per_tick(0, 20, &mut acc).unwrap(), 0);
    let erro = per_tick(10, 0, &mut acc).unwrap_err();
    assert!(erro.contains("zero"));
    assert_eq!(apply_to(100, 100, 50), 100);
    assert_eq!(apply_to(150, 100, 0), 100);
    assert_eq!(apply_to(u32::MAX - 1, u32::MAX, 100), u32::MAX);

    let mut acc_grande = RegenAccumulator::default();
    assert_eq!(per_tick(u32::MAX, 1, &mut acc_grande).unwrap(), u32::MAX);
}

#[test]
fn progressao_cobre_curva_invalida_e_fronteiras() {
    assert!(ExpCurve::new(Vec::new()).is_err());
    assert!(ExpCurve::new(vec![1]).is_err());
    assert!(ExpCurve::new(vec![0, 10, 9]).is_err());

    let unico = ExpCurve::new(vec![0]).unwrap();
    assert_eq!(unico.max_level(), 1);
    assert_eq!(
        grant_exp(LevelState::default(), 50, &unico),
        LevelState {
            level: 1,
            exp_into_level: 50
        }
    );
    assert_eq!(
        exp_to_next(
            LevelState {
                level: 1,
                exp_into_level: 0
            },
            &unico
        ),
        None
    );

    let tabela = ExpCurve::new(vec![0, 100]).unwrap();
    assert_eq!(
        exp_to_next(
            LevelState {
                level: 0,
                exp_into_level: 0
            },
            &tabela
        ),
        None
    );
    assert_eq!(
        grant_exp(
            LevelState {
                level: 2,
                exp_into_level: 50
            },
            1_000,
            &tabela
        ),
        LevelState {
            level: 2,
            exp_into_level: 1_050
        }
    );
}

#[test]
fn aritmetica_cobre_divisao_por_zero_arredondamento_e_overflow() {
    assert_eq!(div_round(1, 0), None);
    assert_eq!(div_round(5, 2), Some(3));
    assert_eq!(div_round(3, 2), Some(2));
    assert_eq!(div_round(0, 7), Some(0));
    assert_eq!(div_round(u64::MAX, 1), Some(u64::MAX));
    assert_eq!(mul_bps(10, 500), 0);
    assert_eq!(mul_bps(u32::MAX, 20_000), u32::MAX);
    assert_eq!(Bps::new(20_000).clamp(Bps::ZERO, Bps::FULL), Bps::FULL);
    assert_eq!(Bps::from_percent(u32::MAX).raw(), u32::MAX);
}

#[test]
fn economia_cobre_zero_arredondamento_e_overflow() {
    assert_eq!(
        repasse(Dinheiro::new(1_000), SHARE_PADRAO_BPS).unidades(),
        400
    );
    assert_eq!(repasse(Dinheiro::ZERO, SHARE_PADRAO_BPS).unidades(), 0);
    assert_eq!(repasse(Dinheiro::new(1_000), Bps::ZERO).unidades(), 0);
    assert_eq!(repasse(Dinheiro::new(1), Bps::new(5_000)).unidades(), 1);
    assert_eq!(repasse(Dinheiro::new(1), Bps::new(4_999)).unidades(), 0);
    assert_eq!(
        repasse(Dinheiro::new(u64::MAX), Bps::FULL).unidades(),
        u64::MAX
    );
    assert_eq!(
        repasse(Dinheiro::new(u64::MAX), Bps::new(u32::MAX)).unidades(),
        u64::MAX
    );
}

#[test]
fn movimento_cobre_zero_terreno_arredondamento_e_overflow() {
    assert_eq!(deslocamento(5, 2, TERRENO_NEUTRO_BPS), 10);
    assert_eq!(deslocamento(5, 2, Bps::new(5_000)), 5);
    assert_eq!(deslocamento(0, 10, TERRENO_NEUTRO_BPS), 0);
    assert_eq!(deslocamento(10, 0, TERRENO_NEUTRO_BPS), 0);
    assert_eq!(deslocamento(10, 1, Bps::ZERO), 0);
    assert_eq!(deslocamento(1, 1, Bps::new(5_000)), 1);
    assert_eq!(deslocamento(1, 1, Bps::new(4_999)), 0);
    assert_eq!(
        deslocamento(u32::MAX, u32::MAX, Bps::new(u32::MAX)),
        u64::MAX
    );
}

#[test]
fn hash_e_cenario_com_semente_zero_sao_estaveis() {
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(hash_hex(0), "0000000000000000");
    let cenario = Cenario {
        seed: 0,
        ..Cenario::referencia()
    };
    let a = executar(&cenario);
    let b = executar(&cenario);
    assert_eq!(a.texto, b.texto);
    assert_eq!(a.hash, b.hash);
    assert_eq!(a.rounds.len(), 12);
}
