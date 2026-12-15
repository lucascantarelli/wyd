//! Dano e mitigação — a cadeia documentada, sem `f64` (`S2`).
//!
//! Fonte dos números e da ordem: `deprecated/crates/wyd-sim/src/formula/damage.rs` e
//! `deprecated/docs/wyd/skills.md` §5. A fixture de 250 é a mesma do golden legado; ela é
//! derivada do documento, não de uma nova captura de cliente.
//!
//! Ordem: `base + atributo + equipamento` → `skill` → `buff` → `crítico` →
//! `perfuração/defesa` → `resistência` → `absorção` → saturação em zero.

use crate::dominio::aritmetica::mul_bps;
use crate::modelo::atributos::Bps;
use crate::modelo::dano::DamageInput;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Origem declarada dos números e da ordem.
pub const STAT_SOURCE: &str =
    "deprecated/crates/wyd-sim/src/formula/damage.rs §3.2.1; deprecated/docs/wyd/skills.md §5";

/// Poder de ataque antes dos percentuais.
#[must_use]
pub fn attack_power(base: u32, attribute: u32, gear_attack: u32) -> u32 {
    base.saturating_add(attribute).saturating_add(gear_attack)
}

/// Defesa efetiva depois da perfuração.
#[must_use]
pub fn effective_defense(defense: u32, pierce: u32) -> u32 {
    defense.saturating_sub(pierce)
}

/// Dano depois da absorção, saturando em zero.
#[must_use]
pub fn damage_after_absorb(base: u32, absorb: u32) -> u32 {
    base.saturating_sub(absorb)
}

/// Executa a cadeia completa.
#[must_use]
pub fn damage_chain(input: &DamageInput) -> u32 {
    let bruto = attack_power(input.base, input.attribute, input.gear_attack);
    let com_skill = input.skill_bps.apply(bruto);
    let com_buff = input.buff_bps.apply(com_skill);
    let com_critico = input.crit_multiplier_bps.apply(com_buff);
    let apos_defesa = com_critico.saturating_sub(effective_defense(input.defense, input.pierce));
    let resist = input.resist_bps.clamp(Bps::ZERO, Bps::FULL);
    let apos_resistencia = apos_defesa.saturating_sub(mul_bps(apos_defesa, resist.raw()));
    damage_after_absorb(apos_resistencia, input.absorb)
}

/// Entrada do golden documentado de 250 de dano.
#[must_use]
pub fn fixture_250() -> DamageInput {
    DamageInput {
        base: 100,
        attribute: 20,
        gear_attack: 10,
        skill_bps: Bps::from_percent(150),
        buff_bps: Bps::from_percent(110),
        crit_multiplier_bps: Bps::from_percent(200),
        pierce: 30,
        defense: 100,
        resist_bps: Bps::from_percent(25),
        absorb: 19,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonte_esta_declarada() {
        assert!(STAT_SOURCE.contains("deprecated/crates/wyd-sim"));
        assert!(STAT_SOURCE.contains("skills.md"));
    }

    #[test]
    fn reproduz_a_fixture_documentada_de_250() {
        assert_eq!(damage_chain(&fixture_250()), 250);
    }

    #[test]
    fn entrada_neutra_e_absorcao_saturam() {
        assert_eq!(damage_chain(&DamageInput::new(123)), 123);
        assert_eq!(damage_after_absorb(10, 30), 0);
    }

    #[test]
    fn perfuracao_consome_defesa_antes_do_dano() {
        let sem = DamageInput {
            base: 100,
            defense: 90,
            ..DamageInput::new(0)
        };
        assert_eq!(damage_chain(&sem), 10);
        assert_eq!(damage_chain(&DamageInput { pierce: 40, ..sem }), 50);
    }
}
