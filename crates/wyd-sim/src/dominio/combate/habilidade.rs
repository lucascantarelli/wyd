//! Habilidade de golpe normalizada do catálogo (`content.skill_catalog`).
//!
//! O `wyd-sim` recebe os campos crus que a fórmula lê; a leitura do banco e a
//! validação de faixa ficam nas bordas. Fonte dos campos: `SkillData.csv` /
//! `Basedef.h` (`STRUCT_SPELL`), já persistido em `content.skill_catalog`.

/// Linha de skill necessária ao cálculo do ataque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HabilidadeDeGolpe {
    /// Índice `STRUCT_SPELL` (`0..=247`).
    pub indice: u16,
    /// Custo base de MP (`ManaSpent`).
    pub mana_spent: u16,
    /// `InstanceType` (`1..=5` dano elemental, `6` cura, `7+` efeito).
    pub instance_type: u8,
    /// `InstanceValue` (base do dano ou do efeito).
    pub instance_value: i32,
    /// `AffectValue` (usado por buffs 11/13/41/43/44/45).
    pub affect_value: i32,
    /// `true` para passiva: não pode ser conjurada em ataque.
    pub passive: bool,
    /// `MaxTarget` (índice máximo legado de `Dam[]`).
    pub max_target: u8,
    /// `Range` em tiles; zero mantém o alcance do corpo a corpo.
    pub range_tiles: u8,
    /// `Aggressive` (1 = hostil).
    pub aggressive: bool,
    /// `TargetType` de interface.
    pub target_type: u8,
    /// `bParty` (1 = skill de grupo).
    pub party: bool,
}

impl HabilidadeDeGolpe {
    /// `true` quando a habilidade tem dano direto na fórmula do ataque.
    ///
    /// `InstanceType` 6 (cura), 7–12 (controle/teleporte/evocação) e buffs
    /// (`InstanceType` 0) não são dano direto; a Tempestade (79) tem ramo
    /// próprio em `1..=5` e já está coberta.
    #[must_use]
    pub fn causa_dano(&self) -> bool {
        (1..=5).contains(&self.instance_type) || self.indice == 79
    }
}
