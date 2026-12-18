//! Entrada de um cenário de paridade (`S4`).

use crate::modelo::atributos::Bps;

/// Entrada de um duelo simulado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cenario {
    /// Semente do gerador.
    pub seed: u64,
    /// Quantidade de rounds.
    pub rounds: u32,
    /// Dano base do atacante.
    pub ataque: u32,
    /// Defesa do alvo.
    pub defesa: u32,
    /// Vida inicial do alvo.
    pub vida: u32,
    /// Chance de acerto em bps.
    pub chance_acerto: Bps,
}

impl Cenario {
    /// Duelo de referência usado nos testes e no contrato.
    #[must_use]
    pub fn referencia() -> Self {
        Self {
            seed: 42,
            rounds: 12,
            ataque: 120,
            defesa: 30,
            vida: 1_000,
            chance_acerto: Bps::from_percent(85),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn referencia_fixa_a_entrada_contratual() {
        let cenario = Cenario::referencia();
        assert_eq!(cenario.seed, 42);
        assert_eq!(cenario.rounds, 12);
        assert_eq!(cenario.ataque, 120);
        assert_eq!(cenario.defesa, 30);
        assert_eq!(cenario.vida, 1_000);
        assert_eq!(cenario.chance_acerto.raw(), 8_500);
    }
}
