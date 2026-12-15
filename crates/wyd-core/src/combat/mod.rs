//! Compatibilidade do combate (`C2`).
//!
//! A regra mora em [`crate::dominio::combate`]; este módulo mantém o caminho público
//! histórico e não recalcula a fórmula do `wyd-sim`.

pub use crate::dominio::combate::{
    attack_power, damage_after_absorb, damage_chain, effective_defense, mul_bps, sem_vida,
    AttackRules, Bps, DamageInput, Durability, STAT_SOURCE,
};
