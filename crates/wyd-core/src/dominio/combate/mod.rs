//! Modelo puro de combate da fatia `WYDCORE-F2` e `C2`.
//!
//! A cadeia de dano de sete etapas **não mora aqui**: ela é reexportada de
//! [`wyd_sim::damage`] (`RF-CORE-004`, `LCORE-03`, contrato C3). O `core` decide alvo e
//! momento, aplica o resultado e persiste; não recalcula a fórmula. Alcance, durabilidade
//! e a regra de morte ficam separados nos submodules `ataque`, `defesa` e `morte`.

pub mod ataque;
pub mod contexto;
pub mod defesa;
pub mod habilidades;
pub mod morte;
pub mod resolucao;

pub use ataque::AttackRules;
pub use contexto::{
    alvo_de_personagem, caster_de_personagem, custo_de_skill, validar_habilidade,
    RecusaDeHabilidade,
};
pub use defesa::Durability;
pub use habilidades::{CatalogoDeHabilidades, ErroHabilidade};
pub use morte::sem_vida;
pub use resolucao::{
    pronto_para_atacar, resolver_golpe, DecisaoDeGolpe, PedidoDeGolpe, ResultadoDeGolpe,
};
pub use wyd_sim::arithmetic::{mul_bps, Bps};
pub use wyd_sim::damage::{
    attack_power, damage_after_absorb, damage_chain, effective_defense, DamageInput, STAT_SOURCE,
};
pub use wyd_sim::dominio::combate::{
    double_critical, AlvoDeGolpe, CasterDeGolpe, GeradorMsvc, GolpeResolvido, HabilidadeDeGolpe,
};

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
}
