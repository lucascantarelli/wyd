//! Modelo puro de combate da fatia `WYDCORE-F2`.
//!
//! A cadeia de dano de sete etapas **não mora aqui**: ela é do [`wyd_sim::damage`]
//! (`RF-CORE-004`, `LCORE-03`, contrato C3) e este módulo apenas a reexporta, junto da
//! aritmética em basis points de [`wyd_sim::arithmetic`]. O `core` decide alvo e momento,
//! aplica o resultado e persiste; não recalcula a fórmula.
//!
//! O que este módulo possui é comportamento com estado: alcance (Chebyshev em tiles) e o
//! modelo de desgaste. Nenhuma função usa `f32`/`f64`, relógio ou aleatório.

pub use wyd_sim::arithmetic::{mul_bps, Bps};
pub use wyd_sim::damage::{
    attack_power, damage_after_absorb, damage_chain, effective_defense, DamageInput, STAT_SOURCE,
};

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

/// Modelo de durabilidade: cada uso consome `wear`, saturando em zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Durability {
    current: u32,
    max: u32,
}

impl Durability {
    /// Cria com `current` limitado a `max`; `max` zero é item sem durabilidade.
    pub fn new(current: u32, max: u32) -> Self {
        Self {
            current: current.min(max),
            max,
        }
    }

    /// Durabilidade restante.
    pub fn current(self) -> u32 {
        self.current
    }

    /// Aplica desgaste e devolve o restante.
    pub fn wear(self, amount: u32) -> Self {
        Self {
            current: self.current.saturating_sub(amount),
            max: self.max,
        }
    }

    /// `true` quando o item ainda pode ser usado.
    pub fn usable(self) -> bool {
        self.current > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prova que o `core` usa a fórmula do `sim`: mudar o `sim` derruba este teste.
    #[test]
    fn formula_reexportada_e_a_do_sim() {
        // Mesma entrada e mesmo resultado do golden do legado
        // (`deprecated/crates/wyd-sim/src/formula/damage.rs`).
        assert_eq!(damage_chain(&wyd_sim::damage::fixture_250()), 250);
        assert_eq!(attack_power(100, 20, 10), 130);
        assert_eq!(effective_defense(90, 1_000), 0);
        assert_eq!(damage_after_absorb(41, 40), 1);
        assert_eq!(Bps::from_percent(150).apply(100), 150);
        assert!(STAT_SOURCE.contains("deprecated/crates/wyd-sim"));
    }

    #[test]
    fn entrada_neutra_e_absorcao_saturam() {
        assert_eq!(damage_chain(&DamageInput::new(123)), 123);
        assert_eq!(damage_after_absorb(10, 30), 0);
    }

    #[test]
    fn alcance_e_chebyshev_e_zero_e_invalido() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        assert!(regras.in_range((10, 10), (12, 12)));
        assert!(!regras.in_range((10, 10), (13, 10)));
        assert_eq!(regras.distance((10, 10), (13, 15)), 5);
        assert_eq!(AttackRules::new(0, 1_000), None);
    }

    #[test]
    fn durabilidade_satura_e_para_de_ser_usavel() {
        let item = Durability::new(5, 10).wear(3);
        assert_eq!(item.current(), 2);
        assert!(item.usable());
        assert!(!item.wear(9).usable());
        assert_eq!(Durability::new(99, 10).current(), 10);
    }
}
