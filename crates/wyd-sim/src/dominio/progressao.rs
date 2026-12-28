//! Progressão por tabela de EXP (`S2`).
//!
//! Fonte: `deprecated/crates/wyd-sim/src/formula/progression.rs`. O build 7662 **não
//! publica** a curva de EXP (`deprecated/docs/wyd/progressao.md` §7). Por isso não há
//! constante inventada: a fórmula recebe uma [`ExpTable`] do conteúdo e apenas aplica os
//! limiares. Nível máximo do Mortal é 400; o excedente é retido.

use crate::modelo::nivel::LevelState;

/// Nível máximo do Mortal.
pub const MAX_LEVEL: u16 = 400;

/// Curva de EXP cumulativa, indexada por nível 1-based.
pub trait ExpTable {
    /// EXP acumulada para alcançar o nível, se a tabela cobrir.
    fn exp_for_level(&self, level: u16) -> Option<u64>;
    /// Último nível descrito.
    fn max_level(&self) -> u16;
}

/// Curva em memória, validada na construção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpCurve {
    thresholds: Vec<u64>,
}

impl ExpCurve {
    /// Valida uma curva cumulativa (primeiro limiar zero, nunca retrocede).
    pub fn new(thresholds: Vec<u64>) -> Result<Self, &'static str> {
        let Some(&primeiro) = thresholds.first() else {
            return Err("tabela de EXP vazia");
        };
        if primeiro != 0 {
            return Err("tabela de EXP precisa começar em zero");
        }
        if thresholds.windows(2).any(|par| par[1] < par[0]) {
            return Err("tabela de EXP não pode retroceder");
        }
        Ok(Self { thresholds })
    }
}

impl ExpTable for ExpCurve {
    fn exp_for_level(&self, level: u16) -> Option<u64> {
        self.thresholds
            .get(usize::from(level).checked_sub(1)?)
            .copied()
    }

    fn max_level(&self) -> u16 {
        u16::try_from(self.thresholds.len())
            .unwrap_or(MAX_LEVEL)
            .min(MAX_LEVEL)
    }
}

/// Aplica EXP e devolve o novo estado; no teto o excedente é retido.
#[must_use]
pub fn grant_exp(state: LevelState, amount: u64, table: &impl ExpTable) -> LevelState {
    let teto = table.max_level().clamp(1, MAX_LEVEL);
    let mut nivel = state.level.clamp(1, teto);
    let mut restante = state.exp_into_level.saturating_add(amount);
    while nivel < teto {
        let Some(atual) = table.exp_for_level(nivel) else {
            break;
        };
        let Some(proximo) = table.exp_for_level(nivel.saturating_add(1)) else {
            break;
        };
        let custo = proximo.saturating_sub(atual);
        if restante < custo {
            break;
        }
        restante -= custo;
        nivel += 1;
    }
    LevelState {
        level: nivel,
        exp_into_level: restante,
    }
}

/// Aplica ganho de EXP sobre o total cumulativo do banco e devolve `(nível, total)`.
///
/// A curva e o teto vêm do conteúdo (`g_pNextLevel` para o Mortal); o excedente
/// é retido e o total nunca passa de `teto_total`.
#[must_use]
pub fn aplicar_ganho_de_exp(
    nivel: u16,
    exp_total: u64,
    ganho: u64,
    table: &impl ExpTable,
    teto_total: u64,
) -> (u16, u64) {
    let teto_nivel = table.max_level().clamp(1, MAX_LEVEL);
    let nivel_inicial = nivel.clamp(1, teto_nivel);
    let base = table.exp_for_level(nivel_inicial).unwrap_or(0);
    let dentro = exp_total.saturating_sub(base);
    let estado = grant_exp(
        LevelState {
            level: nivel_inicial,
            exp_into_level: dentro,
        },
        ganho,
        table,
    );
    let base_novo = table.exp_for_level(estado.level).unwrap_or(0);
    let total = base_novo
        .saturating_add(estado.exp_into_level)
        .min(teto_total);
    (estado.level, total)
}

/// EXP que falta para o próximo nível, ou `None` no teto.
#[must_use]
pub fn exp_to_next(state: LevelState, table: &impl ExpTable) -> Option<u64> {
    let atual = table.exp_for_level(state.level)?;
    let proximo = table.exp_for_level(state.level.checked_add(1)?)?;
    Some(
        proximo
            .saturating_sub(atual)
            .saturating_sub(state.exp_into_level),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabela() -> ExpCurve {
        ExpCurve::new(vec![0, 100, 300, 600]).expect("curva válida")
    }

    #[test]
    fn curva_invalida_e_recusada() {
        assert!(ExpCurve::new(vec![]).is_err());
        assert!(ExpCurve::new(vec![1]).is_err());
        assert!(ExpCurve::new(vec![0, 50, 40]).is_err());
    }

    #[test]
    fn sobe_varios_niveis_sem_perder_exp() {
        let estado = grant_exp(LevelState::default(), 250, &tabela());
        assert_eq!(estado.level, 2);
        assert_eq!(estado.exp_into_level, 150);
        assert_eq!(exp_to_next(estado, &tabela()), Some(50));
    }

    #[test]
    fn no_teto_retem_excedente() {
        let estado = grant_exp(LevelState::default(), 1_000, &tabela());
        assert_eq!(estado.level, 4);
        assert_eq!(estado.exp_into_level, 400);
        assert_eq!(exp_to_next(estado, &tabela()), None);
    }

    #[test]
    fn ganho_sobre_total_cumulativo_sobe_niveis_e_respeita_teto() {
        let curva = tabela();
        let (nivel, total) = aplicar_ganho_de_exp(1, 50, 250, &curva, 1_000);
        assert_eq!((nivel, total), (3, 300));
        let (nivel, total) = aplicar_ganho_de_exp(3, 600, 9_999, &curva, 800);
        assert_eq!((nivel, total), (4, 800));
    }
}
