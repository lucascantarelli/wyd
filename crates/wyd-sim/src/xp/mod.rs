//! Progressão por tabela de EXP (`deprecated/crates/wyd-sim/src/formula/progression.rs`).
//!
//! O build 7662 **não publica** a curva de EXP (`deprecated/docs/wyd/progressao.md` §7).
//! Por isso não há constante inventada: a fórmula recebe uma [`ExpTable`] do conteúdo e
//! apenas aplica os limiares. Nível máximo do Mortal é 400; o excedente é retido.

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

/// Nível e EXP dentro dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LevelState {
    /// Nível atual.
    pub level: u16,
    /// EXP acumulada dentro do nível.
    pub exp_into_level: u64,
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
}
