//! Fórmulas de ataque do legado (`Basedef.cpp`/`_MSG_Attack.cpp`), puras.
//!
//! Fontes: `docs/migration/game-rules.md` §4, `Source/Code/Basedef.cpp`
//! (`BASE_GetDamage`, `BASE_GetSkillDamage`, `BASE_GetManaSpent`,
//! `GetParryRate`) e `Source/Code/TMSrv/_MSG_Attack.cpp`, todos recuperados do
//! histórico git (`4a53d027^`). Os números são `V` na referência e ficam `H`
//! no cliente 7662 até captura; o `wyd-sim` só executa a fórmula recebida.
//!
//! Unidade de entrada é a de `STRUCT_MOB`/`STRUCT_SCORE`: `CurrentScore` já
//! resolvido pela borda (equipamento/affects/persistência). Ordem preservada:
//! crítico parcial → AC (×3 PvP no corpo a corpo) → `BASE_GetDamage`/
//! `BASE_GetSkillDamage` → crítico total → aparo → perfuração PvP → forçar →
//! reflexo.

mod critico;
mod dano;
mod dano_golpe;
mod dano_skill;
mod habilidade;

pub use critico::{double_critical, GeradorMsvc};
pub use dano::{base_damage, base_skill_damage, MAX_DAMAGE};
pub use dano_skill::{
    mana_spent, parry_rate, resolve_parry, skill_base_damage, skill_resist_scale,
};
pub use habilidade::HabilidadeDeGolpe;

/// Atacante com o `CurrentScore` já resolvido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CasterDeGolpe {
    /// Classe do cliente (`0` TK, `1` Foema, `2` BeastMaster, `3` Huntress).
    pub classe: i16,
    /// Nível (`CurrentScore.Level`).
    pub nivel: i32,
    /// Força (`CurrentScore.Str`).
    pub forca: i32,
    /// Inteligência (`CurrentScore.Int`).
    pub inteligencia: i32,
    /// Destreza (`CurrentScore.Dex`).
    pub destreza: i32,
    /// Dano corrente (`CurrentScore.Damage`), já com `EF_DAMAGE` do legado.
    pub dano_atual: i32,
    /// Poder mágico (`CurrentScore.Magic`).
    pub magia: i32,
    /// `CurrentScore.Special[0..3]`; as árvores usam índices `1..=3`.
    pub especiais: [i32; 4],
    /// `MOB.Critical` cru (`EF_CRITICAL/4` no score legado).
    pub critico: i32,
    /// `MOB.LearnedSkill` (bits `0..=31`; Sephira usa `skillnum % 24`).
    pub mascara_aprendidas: u32,
    /// `CurrentScore.AttackRun` (byte velocidade).
    pub attack_run: u8,
    /// `MOB.SaveMana`.
    pub save_mana: i32,
    /// `WeaponDamage` (arma + mão secundária); `H` até o catálogo de efeitos.
    pub weapon_damage: i32,
    /// MP atual do atacante (consumido por skill/Exterminar).
    pub mp_atual: i32,
    /// HP atual do atacante (Julgamento Divino soma e reduz).
    pub hp_atual: i32,
    /// `MOB.Rsv` (bits de `RSV_CAST`, etc.).
    pub rsv: i32,
    /// `ForceMobDamage` (afect 30/37).
    pub forca_mob_dano: i32,
    /// `ForceDamage` (afect 37).
    pub force_damage: i32,
    /// `PvPDamage` percentual (`AtaquePvP`).
    pub pvp_damage: i32,
}

impl CasterDeGolpe {
    /// `CurrentScore.Special[kind]` (árvores `1..=3`; índice 0 fica de fora).
    #[must_use]
    pub fn especial_da_arvore(&self, kind: i32) -> i32 {
        usize::try_from(kind)
            .ok()
            .and_then(|indice| self.especiais.get(indice).copied())
            .unwrap_or(0)
    }

    /// Maestria de mitigação do TK (`Noção de Combate`, bit 14, `Special[2]/20`).
    #[must_use]
    pub fn maestria_mitigacao(&self) -> i32 {
        if self.classe == 0 && self.mascara_aprendidas & (1 << 14) != 0 {
            (self.especial_da_arvore(2) / 20).clamp(0, 15)
        } else {
            0
        }
    }

    /// Crítico efetivo: cru + bônus de TK bit 7 / HT bit 18 (`Special[3]`, Dex).
    #[must_use]
    pub fn critico_efetivo(&self) -> i32 {
        let tk = self.classe == 0 && self.mascara_aprendidas & (1 << 7) != 0;
        let ht = self.classe == 3 && self.mascara_aprendidas & (1 << 18) != 0;
        let bonus = if tk || ht {
            (((self.especial_da_arvore(3) + 1) / 10) + self.destreza / 75).max(4)
        } else {
            0
        };
        (self.critico + bonus).clamp(0, 255)
    }

    /// `attackdex` legado do atacante no cálculo do aparo.
    #[must_use]
    pub fn attack_dex_para_aparo(&self) -> i32 {
        let mut dex = self.destreza / 5;
        if self.mascara_aprendidas & (1 << 24) != 0 {
            dex += 100;
        }
        if self.rsv & 0x40 != 0 {
            dex += 500;
        }
        dex
    }

    /// Bit de `LearnedSkill` dessa skill (`indice % 24`).
    #[must_use]
    pub fn aprendeu(&self, indice: u16) -> bool {
        let bit = u32::from(indice % 24);
        self.mascara_aprendidas & (1 << bit) != 0
    }
}

/// Alvo com o `CurrentScore` já resolvido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlvoDeGolpe {
    /// Classe do cliente do alvo.
    pub classe: i16,
    /// Armadura corrente (`CurrentScore.Ac`).
    pub ac: i32,
    /// Destreza corrente (`CurrentScore.Dex`).
    pub destreza: i32,
    /// `Resist[0..3]` (fogo, gelo, sagrado, trovão na referência).
    pub resistencias: [i16; 4],
    /// `true` para personagem jogador (índice `< MAX_USER` no legado).
    pub e_jogador: bool,
    /// `true` para criatura do clã 4 (também sofre perfuração PvP).
    pub cla_quatro: bool,
    /// `Parry` somado do alvo (equipamento/afect; `0` quando não há fonte).
    pub parry_add: i32,
    /// `Rsv` do alvo (bit `0x200` = bloqueio).
    pub rsv: i32,
    /// `ReflectDamage` do alvo.
    pub refletir_dano: i32,
    /// `ReflectPvP` percentual do alvo.
    pub refletir_pvp_pct: i32,
}

/// Contexto de um golpe em um alvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntradaDeGolpe {
    /// Atacante resolvido.
    pub caster: CasterDeGolpe,
    /// Alvo resolvido.
    pub alvo: AlvoDeGolpe,
    /// Habilidade quando `usar_skill`; `None` = corpo a corpo.
    pub habilidade: Option<HabilidadeDeGolpe>,
    /// Bitfield de `double_critical` calculado uma vez por pacote.
    pub critico_duplo: u8,
    /// Posição do alvo no `Dam[]` (o proc de Lâmina Aérea só dispara em `i == 0`).
    pub indice_alvo: u16,
    /// `true` quando o pacote tem `AttackTwo` ou maior (2+ alvos).
    pub permite_proc_aereo: bool,
    /// Clima corrente (`0` neutro; 1/2 escalam elementos 2/3/5).
    pub clima: i32,
}

/// Resultado de um golpe no alvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GolpeResolvido {
    /// Dano final; `-3`/`-4` são os códigos legados de aparo/bloqueio.
    pub dano: i32,
    /// `DoubleCritical` do pacote (inclui bit 4 do proc de Lâmina Aérea).
    pub critico_duplo: u8,
}

/// Resolve o golpe completo por alvo na ordem do legado.
#[must_use]
pub fn resolver_golpe(rng: &mut GeradorMsvc, entrada: &EntradaDeGolpe) -> GolpeResolvido {
    dano::resolver_golpe(rng, entrada)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caster_deriva_maestria_critico_e_bit_de_aprendida() {
        let mut caster = CasterDeGolpe {
            classe: 0,
            especiais: [0, 10, 200, 30],
            mascara_aprendidas: (1 << 14) | (1 << 7),
            destreza: 150,
            critico: 10,
            ..CasterDeGolpe::default()
        };
        assert_eq!(caster.maestria_mitigacao(), 10);
        assert_eq!(caster.critico_efetivo(), 10 + 5); // (30+1)/10 + 150/75 = 3+2
        assert!(caster.aprendeu(14));
        caster.mascara_aprendidas |= 1 << 24;
        assert_eq!(caster.attack_dex_para_aparo(), 30 + 100);
    }

    #[test]
    fn habilidade_classifica_dano_direto() {
        let hab = HabilidadeDeGolpe {
            indice: 2,
            mana_spent: 10,
            instance_type: 1,
            instance_value: 13,
            affect_value: 0,
            passive: false,
            max_target: 2,
            range_tiles: 3,
            aggressive: true,
            target_type: 1,
            party: false,
        };
        assert!(hab.causa_dano());
        assert!(!HabilidadeDeGolpe {
            instance_type: 6,
            ..hab
        }
        .causa_dano());
    }
}
