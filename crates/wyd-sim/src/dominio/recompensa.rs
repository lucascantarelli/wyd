//! Fórmulas puras de recompensa ao matar (`MobKilled.cpp` do 7662).
//!
//! Fonte: `GetExpApply` (`GetFunc.cpp:1028`), ramo solo Mortal de
//! `MobKilled.cpp:1275-1399`, ouro em `MobKilled.cpp:2693` e tabela de drop em
//! `Basedef.cpp:222-239` (`drop::divisor_base`). O sorteio vem de fora (closure
//! ou RNG do servidor); aqui só há aritmética inteira. Bônus de `ExpBonus`/fada,
//! RvR, novato e `DOUBLEMODE` seguem a ordem da referência (`V` referência);
//! paridade exata de `float`, ordem de rolls e eventos sem captura 7662 ficam `H`.

/// Limite de nível do 7662 (`MAX_LEVEL` de `Basedef.h`), usado em `GetExpApply`.
pub const MAX_LEVEL_LEGADO: i32 = 399;
/// Teto de EXP do Mortal (`g_pNextLevel[MAX_LEVEL+1]`).
pub const TETO_DE_EXP: i64 = 4_100_000_000;
/// Teto de moeda do personagem no legado.
pub const TETO_DE_MOEDA: i64 = 2_000_000_000;
/// Bônus de ouro máximo por abate.
pub const TETO_DE_OURO_POR_ABATE: i64 = 2_000;

/// `GetExpApply`: EXP do mob ajustada pela diferença de nível atacante/alvo.
///
/// Os dois níveis são 0-based, como `CurrentScore.Level` no legado. Fora da
/// faixa válida devolve a EXP crua, sem escala.
#[must_use]
pub fn exp_apply(exp: i64, nivel_atacante: i32, nivel_alvo: i32) -> i64 {
    if nivel_alvo > MAX_LEVEL_LEGADO + 1 || nivel_atacante < 0 || nivel_alvo < 0 {
        return exp;
    }
    let atacante = nivel_atacante.saturating_add(1);
    let alvo = nivel_alvo.saturating_add(1);
    let mut multiplo = i64::from(alvo)
        .saturating_mul(100)
        .checked_div(i64::from(atacante))
        .unwrap_or(0);
    if multiplo < 80 && atacante >= 50 {
        multiplo = multiplo.saturating_mul(2).saturating_sub(100);
    } else if multiplo > 200 {
        multiplo = 200;
    }
    multiplo = multiplo.max(0);
    exp.saturating_mul(multiplo).saturating_add(1) / 100
}

/// Ajustes de evento e bônus do abate conforme `MobKilled.cpp`.
///
/// Os eventos globais (`KefraLive`, `DOUBLEMODE`), o RvR e o `g_pFairyContent`
/// não têm fonte no modelo atual; ficam zerados em produção. O bônus de EXP da
/// fada em `Equip[13]` chega em `exp_bonus` pelo servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ContextoDeAbate {
    /// `ExpBonus` do atacante (fada + itens de grau 7 + itens com gema Coral); só aplica com `1..=499`.
    pub exp_bonus: i64,
    /// `g_pFairyContent[0]` somado ao `ExpBonus` quando o bônus é válido.
    pub fada: i64,
    /// `g_pRvrWar.Bonus` igual ao clã do atacante: +5%.
    pub rvr_bonus_igual_cla: bool,
    /// `KefraLive != 0`; quando `false`, o legado divide a EXP por 2.
    pub kefra_ativa: bool,
    /// `NewbieEventServer`; quando `true`, +25% para nível < 100 e +15% final.
    pub evento_novato: bool,
    /// `DOUBLEMODE`; quando `true`, dobra a EXP.
    pub exp_dobrada: bool,
}

fn reducao_mortal(exp: i64, nivel: i32) -> i64 {
    match nivel {
        i32::MIN..=200 => exp,
        201..=300 => exp.saturating_mul(100) / 107,
        301..=356 => exp.saturating_mul(100) / 125,
        357..=370 => exp.saturating_mul(100) / 170,
        371..=380 => exp.saturating_mul(100) / 210,
        381..=390 => exp.saturating_mul(100) / 260,
        _ => exp / 4,
    }
}

/// EXP concedida a um Mortal solo ao matar um mob.
///
/// `nivel_atacante` e `nivel_alvo` são 0-based. Aplica `GetExpApply`, o
/// escalonamento `450*exp/(30+nível)`, a redução por faixa de nível, o fator
/// 6/10, o teto `eMob`, os ajustes de evento e o teto de 4,1 bilhões.
#[must_use]
pub fn exp_do_abate(
    exp_mob: i64,
    nivel_atacante: i32,
    nivel_alvo: i32,
    contexto: ContextoDeAbate,
) -> i64 {
    let aplicado = exp_apply(exp_mob, nivel_atacante, nivel_alvo);
    if aplicado <= 0 {
        return 0;
    }
    let divisor = i64::from(30i32.saturating_add(nivel_atacante.max(0)));
    let mut exp = 450i64.saturating_mul(aplicado) / divisor.max(1);
    if exp > 0 && exp <= 10_000_000 {
        exp = reducao_mortal(exp, nivel_atacante);
    }
    exp = exp.saturating_mul(6) / 10;
    if exp > aplicado {
        exp = aplicado;
    }
    if (1..500).contains(&contexto.exp_bonus) {
        let bonus = contexto.exp_bonus.saturating_add(contexto.fada).max(0);
        exp = exp.saturating_add(exp.saturating_mul(bonus) / 100);
    }
    if contexto.rvr_bonus_igual_cla {
        exp = exp.saturating_add(exp.saturating_mul(5) / 100);
    }
    if contexto.evento_novato && nivel_atacante < 100 {
        exp = exp.saturating_add(exp / 4);
    }
    if contexto.exp_dobrada {
        exp = exp.saturating_mul(2);
    }
    if !contexto.kefra_ativa {
        exp /= 2;
    }
    if contexto.evento_novato {
        exp = exp.saturating_add(exp.saturating_mul(15) / 100);
    } else {
        exp = exp.saturating_sub(exp.saturating_mul(15) / 100);
    }
    exp.clamp(0, TETO_DE_EXP)
}

/// Ouro concedido ao matar um mob (`MobKilled.cpp:2693`).
///
/// Consome um `rand()` para o portão `UNKGOLD` e, se o portão abrir para mob
/// com moeda, mais um `rand()` para o valor. Devolve `0` quando o portão não
/// abre, o valor passa de 2000 ou o saldo passaria de 2 bilhões.
#[must_use]
pub fn ouro_do_abate(
    moeda_mob: i64,
    nivel_mob: i32,
    moeda_atual: i64,
    rng: &mut impl FnMut() -> u32,
) -> i64 {
    let portao: u32 = match nivel_mob {
        i32::MIN..=9 => 2,
        10..=19 => 4,
        20..=29 => 6,
        30..=49 => 9,
        _ => 18,
    };
    let primeiro = rng();
    if moeda_mob <= 0 || i64::from(primeiro) % (i64::from(portao) + 1) != 0 {
        return 0;
    }
    let segundo = rng();
    let base = (moeda_mob + 1) / 4;
    let bruto = 4i64.saturating_mul(i64::from(segundo) % (base + 1) + base + moeda_mob);
    let valor = bruto.min(TETO_DE_OURO_POR_ABATE);
    if moeda_atual.saturating_add(valor) > TETO_DE_MOEDA {
        return 0;
    }
    valor
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn exp_apply_aplica_multiplo_e_os_limites_do_legado() {
        assert_eq!(exp_apply(1_000, 0, 0), 1_000);
        assert_eq!(exp_apply(1_000, 0, 1), 2_000);
        assert_eq!(exp_apply(1_000, 0, 10), 2_000);
        assert_eq!(exp_apply(1_000, 60, 10), 0);
        assert_eq!(exp_apply(1_000, 60, 34), 140);
        assert_eq!(exp_apply(1_000, 0, -1), 1_000);
        assert_eq!(exp_apply(1_000, -1, 0), 1_000);
        assert_eq!(exp_apply(1_000, 0, 401), 1_000);
    }

    #[test]
    fn abate_solo_mortal_desconta_os_fatores_e_o_teto_emob() {
        let contexto = ContextoDeAbate::default();
        assert_eq!(exp_do_abate(5_000, 0, 1, contexto), 4_250);
        assert_eq!(exp_do_abate(0, 0, 1, contexto), 0);
        let dobrado = ContextoDeAbate {
            kefra_ativa: true,
            evento_novato: true,
            exp_dobrada: true,
            ..ContextoDeAbate::default()
        };
        assert!(exp_do_abate(5_000, 0, 1, dobrado) > 4_250);
    }

    #[test]
    fn bonus_de_evento_segue_a_ordem_da_referencia() {
        // Antes dos eventos: 10.000. ExpBonus 10 + fada 5 => 11.500;
        // RvR +5% => 12.075; novato nível < 100 +25% => 15.093;
        // DOUBLEMODE x2 => 30.186; Kefra ativa não divide; novato +15% => 34.713.
        let contexto = ContextoDeAbate {
            exp_bonus: 10,
            fada: 5,
            rvr_bonus_igual_cla: true,
            evento_novato: true,
            kefra_ativa: true,
            exp_dobrada: true,
        };
        assert_eq!(exp_do_abate(5_000, 0, 1, contexto), 34_713);
        let bonus_invalido = ContextoDeAbate {
            exp_bonus: 500,
            ..contexto
        };
        // Antes dos eventos: 5.000. Bônus 500 é ignorado; RvR +5% => 5.250;
        // nível 100 não ganha +25%; DOUBLEMODE x2 => 10.500; novato +15% => 12.075.
        assert_eq!(exp_do_abate(5_000, 100, 100, bonus_invalido), 12_075);
        let sem_kefra = ContextoDeAbate {
            kefra_ativa: false,
            ..ContextoDeAbate::default()
        };
        assert_eq!(exp_do_abate(5_000, 0, 1, sem_kefra), 4_250);
    }

    #[test]
    fn reducao_por_faixa_segue_os_divisores_do_mortal() {
        assert_eq!(reducao_mortal(1_000, 200), 1_000);
        assert_eq!(reducao_mortal(1_000, 300), 934);
        assert_eq!(reducao_mortal(1_000, 356), 800);
        assert_eq!(reducao_mortal(1_000, 370), 588);
        assert_eq!(reducao_mortal(1_000, 380), 476);
        assert_eq!(reducao_mortal(1_000, 390), 384);
        assert_eq!(reducao_mortal(1_000, 391), 250);
    }

    #[test]
    fn ouro_exige_portao_e_respeita_teto_por_abate_e_saldo() {
        let mut sempre_um = || 1;
        assert_eq!(ouro_do_abate(50, 1, 0, &mut sempre_um), 0);
        assert_eq!(ouro_do_abate(0, 1, 0, &mut || 0), 0);
        assert_eq!(ouro_do_abate(50, 1, 2_000_000_000, &mut || 0), 0);
        let mut sempre_zero = || 0;
        assert_eq!(ouro_do_abate(50, 1, 0, &mut sempre_zero), 248);
    }
}
