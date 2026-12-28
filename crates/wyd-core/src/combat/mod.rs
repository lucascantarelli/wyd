//! Compatibilidade do combate (`C2`).
//!
//! A regra mora em [`crate::dominio::combate`]; este módulo mantém o caminho público
//! histórico e não recalcula a fórmula do `wyd-sim`.

pub use crate::dominio::combate::{
    alvo_de_personagem, attack_power, caster_de_personagem, custo_de_skill, damage_after_absorb,
    damage_chain, double_critical, effective_defense, mul_bps, pronto_para_atacar, resolver_golpe,
    sem_vida, validar_habilidade, AlvoDeGolpe, AttackRules, Bps, CasterDeGolpe,
    CatalogoDeHabilidades, DamageInput, DecisaoDeGolpe, Durability, ErroHabilidade, GeradorMsvc,
    GolpeResolvido, HabilidadeDeGolpe, PedidoDeGolpe, RecusaDeHabilidade, ResultadoDeGolpe,
    STAT_SOURCE,
};
