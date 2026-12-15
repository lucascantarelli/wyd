//! Alcance e cooldown de ataque corpo a corpo (`C2`).

/// Regras de alcance e cooldown de um ataque corpo a corpo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackRules {
    /// Alcance em tiles (Chebyshev), sempre ≥ 1.
    pub range_tiles: u32,
    /// Intervalo mínimo entre ataques em ms.
    pub cooldown_ms: u64,
}

impl AttackRules {
    /// Cria regras válidas; alcance zero é recusado.
    pub fn new(range_tiles: u32, cooldown_ms: u64) -> Option<Self> {
        (range_tiles > 0).then_some(Self {
            range_tiles,
            cooldown_ms,
        })
    }

    /// Distância de Chebyshev entre dois pontos.
    pub fn distance(self, from: (i32, i32), to: (i32, i32)) -> u32 {
        from.0.abs_diff(to.0).max(from.1.abs_diff(to.1))
    }

    /// `true` se o alvo está no alcance.
    pub fn in_range(self, from: (i32, i32), to: (i32, i32)) -> bool {
        self.distance(from, to) <= self.range_tiles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alcance_e_chebyshev_e_zero_e_invalido() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        assert!(regras.in_range((10, 10), (12, 12)));
        assert!(!regras.in_range((10, 10), (13, 10)));
        assert_eq!(regras.distance((10, 10), (13, 15)), 5);
        assert_eq!(AttackRules::new(0, 1_000), None);
    }
}
