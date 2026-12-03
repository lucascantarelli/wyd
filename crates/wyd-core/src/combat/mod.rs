//! Modelo puro de combate da fatia `WYDCORE-F2`.
//!
//! A cadeia de dano é a mesma do legado
//! `deprecated/crates/wyd-sim/src/formula/damage.rs` (sete etapas, inteiros em
//! basis points, piso na divisão): `attack_power → skill → buff → crítico →
//! perfuração/defesa → resistência → absorção`. O `core` não inventa números:
//! a fórmula e a fixture de 250 vêm desse arquivo e de
//! `deprecated/docs/wyd/skills.md` §5.
//!
//! Alcance é distância de Chebyshev em tiles; durabilidade é um modelo de
//! desgaste saturante. Nenhuma função usa `f32`/`f64`, relógio ou aleatório.

/// Origem declarada dos números da fórmula.
pub const STAT_SOURCE: &str =
    "deprecated/crates/wyd-sim/src/formula/damage.rs §3.2.1; deprecated/docs/wyd/skills.md §5";

/// Basis point: `10_000` = 100%.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bps(u32);

impl Bps {
    /// Zero por cento.
    pub const ZERO: Self = Self(0);
    /// Cem por cento (identidade).
    pub const FULL: Self = Self(10_000);

    /// Valor cru em basis points.
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    /// Converte pontos percentuais (`150` = 150%).
    pub const fn from_percent(points: u32) -> Self {
        Self(points.saturating_mul(100))
    }

    /// Aplica o percentual com truncamento.
    pub fn apply(self, value: u32) -> u32 {
        mul_bps(value, self.0)
    }

    /// Limita a faixa fechada.
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(self.0.clamp(min.0, max.0))
    }

    /// Valor cru.
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Multiplica por basis points, truncando e saturando em `u32::MAX`.
pub fn mul_bps(value: u32, bps: u32) -> u32 {
    let produto = u64::from(value) * u64::from(bps);
    let saida = produto / 10_000;
    if saida > u64::from(u32::MAX) {
        u32::MAX
    } else {
        saida as u32
    }
}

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

/// Poder de ataque antes dos percentuais.
pub fn attack_power(base: u32, attribute: u32, gear_attack: u32) -> u32 {
    base.saturating_add(attribute).saturating_add(gear_attack)
}

/// Defesa efetiva depois da perfuração, nunca negativa.
pub fn effective_defense(defense: u32, pierce: u32) -> u32 {
    defense.saturating_sub(pierce)
}

/// Dano depois da absorção, saturando em zero.
pub fn damage_after_absorb(base: u32, absorb: u32) -> u32 {
    base.saturating_sub(absorb)
}

/// Executa a cadeia de dano inteira.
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

    #[test]
    fn fonte_dos_numeros_esta_declarada() {
        assert!(STAT_SOURCE.contains("deprecated/crates/wyd-sim"));
        assert!(STAT_SOURCE.contains("skills.md"));
    }

    #[test]
    fn fixture_derivada_da_cadeia_documentada() {
        // Mesma entrada e mesmo resultado do golden do legado
        // (`deprecated/crates/wyd-sim/src/formula/damage.rs`,
        // `worked_example_matches_documented_chain`).
        let entrada = DamageInput {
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
        };
        assert_eq!(damage_chain(&entrada), 250);
    }

    #[test]
    fn neutral_input_e_absorcao_saturam() {
        assert_eq!(damage_chain(&DamageInput::new(123)), 123);
        assert_eq!(damage_after_absorb(10, 30), 0);
        assert_eq!(damage_after_absorb(41, 40), 1);
    }

    #[test]
    fn perfuracao_consome_defesa_antes_do_dano() {
        let sem = DamageInput {
            base: 100,
            defense: 90,
            ..DamageInput::new(0)
        };
        assert_eq!(damage_chain(&sem), 10);
        let com = DamageInput { pierce: 40, ..sem };
        assert_eq!(damage_chain(&com), 50);
        assert_eq!(effective_defense(90, 1_000), 0);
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
