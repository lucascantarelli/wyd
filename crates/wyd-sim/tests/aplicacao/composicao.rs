use wyd_sim::aplicacao::calcular_progressao::calcular_progressao;
use wyd_sim::aplicacao::resolver_ataque::resolver_ataque;
use wyd_sim::aplicacao::resolver_drop::resolver_drop;
use wyd_sim::arithmetic::Bps;
use wyd_sim::economy::repasse;
use wyd_sim::economy::Dinheiro;
use wyd_sim::movement::deslocamento;
use wyd_sim::movement::TERRENO_NEUTRO_BPS;
use wyd_sim::xp::{ExpCurve, LevelState};

#[test]
fn ataque_compõe_acerto_e_dano_na_ordem_documentada() {
    let golpe = resolver_ataque(10, 0, Bps::from_percent(100), 0, 5);
    assert!(golpe.acertou);
    assert_eq!(golpe.dano, 5);
    assert_eq!(golpe.vida, 0);

    let erro = resolver_ataque(10, 0, Bps::ZERO, 0, 5);
    assert!(!erro.acertou);
    assert_eq!(erro.vida, 5);
}

#[test]
fn drop_aplica_o_divisor_efetivo_do_conteudo() {
    // O conteúdo já entrega o divisor efetivo (LSIM-10); o caso de uso só aplica a regra.
    assert!(resolver_drop(wyd_sim::drop::SlotDivisor::new(900), 1_800));
    assert!(!resolver_drop(wyd_sim::drop::SlotDivisor::new(900), 1_801));
    assert!(resolver_drop(wyd_sim::drop::SlotDivisor::new(1), 12_345));
}

#[test]
fn progressao_aplica_exp_e_calcula_o_proximo_nivel() {
    let tabela = ExpCurve::new(vec![0, 100, 300]).expect("curva válida");
    let primeiro = calcular_progressao(LevelState::default(), 150, &tabela);
    assert_eq!(primeiro.estado.level, 2);
    assert_eq!(primeiro.estado.exp_into_level, 50);
    assert_eq!(primeiro.exp_para_proximo, Some(150));

    let segundo = calcular_progressao(primeiro.estado, 150, &tabela);
    assert_eq!(segundo.estado.level, 3);
    assert_eq!(segundo.estado.exp_into_level, 0);
    assert_eq!(segundo.exp_para_proximo, None);
}

#[test]
fn fachadas_da_s3_expoem_economia_e_movimento() {
    assert_eq!(
        repasse(Dinheiro::new(1_000), Bps::new(4_000)).unidades(),
        400
    );
    assert_eq!(deslocamento(5, 2, TERRENO_NEUTRO_BPS), 10);
}
