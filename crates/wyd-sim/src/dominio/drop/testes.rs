use super::*;

#[test]
fn base_um_e_zero_caem_sempre_e_multiplo_do_divisor() {
    assert!(drops(SlotDivisor::new(1), 0));
    assert!(drops(SlotDivisor::new(1), 12_345));
    assert!(drops(SlotDivisor::new(0), 7));
    assert!(drops(SlotDivisor::new(900), 0));
    assert!(drops(SlotDivisor::new(900), 900));
    assert!(drops(SlotDivisor::new(900), 1_800));
    assert!(!drops(SlotDivisor::new(900), 1));
    assert!(!drops(SlotDivisor::new(900), 901));
    assert!(drops(SlotDivisor::new(4), 8));
    assert!(!drops(SlotDivisor::new(4), 9));
    assert!(drops(SlotDivisor::new(20_000), 20_000));
    assert!(!drops(SlotDivisor::new(20_000), 20_001));
}

#[test]
fn tabela_base_cobre_os_slots_do_grupo_e_os_demais() {
    assert_eq!(divisor_base(0).raw(), 900);
    assert_eq!(divisor_base(7).raw(), 900);
    assert_eq!(divisor_base(8).raw(), 4);
    assert_eq!(divisor_base(11).raw(), 4);
    assert_eq!(divisor_base(16).raw(), 20_000);
    assert_eq!(divisor_base(56).raw(), 1);
    assert_eq!(divisor_base(63).raw(), 20_000);
    assert_eq!(divisor_base(64).raw(), 1);
}

#[test]
fn escala_por_nivel_reproduz_os_limites_do_legado() {
    let neutro = ContextoDeDrop::default();
    assert_eq!(divisor_efetivo(0, 5, neutro).raw(), 36);
    assert_eq!(divisor_efetivo(0, 10, neutro).raw(), 45);
    assert_eq!(divisor_efetivo(0, 20, neutro).raw(), 54);
    assert_eq!(divisor_efetivo(0, 30, neutro).raw(), 63);
    assert_eq!(divisor_efetivo(0, 40, neutro).raw(), 72);
    assert_eq!(divisor_efetivo(0, 60, neutro).raw(), 891);
    assert_eq!(divisor_efetivo(8, 1, neutro).raw(), 4);
    assert_eq!(divisor_efetivo(11, 1, neutro).raw(), 1);
    assert_eq!(divisor_efetivo(24, 100, neutro).raw(), 2_000);
    assert_eq!(divisor_efetivo(63, 100, neutro).raw(), 18_000);
    assert_eq!(divisor_efetivo(63, 170, neutro).raw(), 12_000);
    assert_eq!(divisor_efetivo(63, 200, neutro).raw(), 10_000);
    assert_eq!(divisor_efetivo(63, 230, neutro).raw(), 8_600);
    assert_eq!(divisor_efetivo(63, 255, neutro).raw(), 7_600);
    assert_eq!(divisor_efetivo(63, 320, neutro).raw(), 10_000);
}

#[test]
fn bonus_do_matador_reduz_o_divisor_e_rsv_quatro_aplica_special2() {
    let bonus = ContextoDeDrop {
        bonus_jogador: 50,
        ..ContextoDeDrop::default()
    };
    let esperado = 99 * ((10_000 / 151) * 900 / 100) / 100;
    assert_eq!(divisor_efetivo(0, 100, bonus).raw(), esperado);
    let rsv = ContextoDeDrop {
        rsv_quatro: true,
        special2: 50,
        ..ContextoDeDrop::default()
    };
    assert_eq!(divisor_efetivo(0, 100, rsv).raw(), 85 * 891 / 100);
    let cap = ContextoDeDrop {
        bonus_jogador: -50,
        ..ContextoDeDrop::default()
    };
    assert_eq!(divisor_efetivo(63, 100, cap).raw(), TETO_DO_DIVISOR);
}

#[test]
fn confirma_drop_consome_rng_na_ordem_do_legado() {
    let neutro = ContextoDeDrop::default();
    let chamadas = std::cell::Cell::new(0u32);
    let mut rng = || {
        chamadas.set(chamadas.get() + 1);
        0
    };
    assert!(confirma_drop(0, 100, neutro, &mut rng));
    assert_eq!(chamadas.get(), 1);
    assert!(confirma_drop(11, 1, neutro, &mut rng));
    assert_eq!(chamadas.get(), 2);
    assert!(!confirma_drop(0, 100, neutro, &mut || 1));
    assert!(confirma_drop(0, 5, neutro, &mut || 36));
    assert!(!confirma_drop(0, 5, neutro, &mut || 37));
}

#[test]
fn divisor_zero_nao_consome_rng_e_cai() {
    let mut rng = || panic!("divisor zero não consome RNG");
    let contexto = ContextoDeDrop {
        bonus_jogador: 1_000_000,
        ..ContextoDeDrop::default()
    };
    assert!(confirma_drop(0, 100, contexto, &mut rng));
}
