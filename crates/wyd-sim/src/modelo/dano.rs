//! Entrada tipada de um golpe (`S2`).

use crate::modelo::atributos::Bps;

/// Entrada de um golpe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageInput {
    /// Dano base da arma/skill.
    pub base: u32,
    /// Parcela de atributo.
    pub attribute: u32,
    /// Parcela de equipamento.
    pub gear_attack: u32,
    /// Poder da skill em bps.
    pub skill_bps: Bps,
    /// Buffs percentuais em bps.
    pub buff_bps: Bps,
    /// Multiplicador de crítico em bps.
    pub crit_multiplier_bps: Bps,
    /// Perfuração de defesa.
    pub pierce: u32,
    /// Defesa do alvo.
    pub defense: u32,
    /// Resistência elemental em bps.
    pub resist_bps: Bps,
    /// Absorção do alvo.
    pub absorb: u32,
}

impl DamageInput {
    /// Entrada neutra: só o dano base.
    #[must_use]
    pub fn new(base: u32) -> Self {
        Self {
            base,
            attribute: 0,
            gear_attack: 0,
            skill_bps: Bps::FULL,
            buff_bps: Bps::FULL,
            crit_multiplier_bps: Bps::FULL,
            pierce: 0,
            defense: 0,
            resist_bps: Bps::ZERO,
            absorb: 0,
        }
    }
}
