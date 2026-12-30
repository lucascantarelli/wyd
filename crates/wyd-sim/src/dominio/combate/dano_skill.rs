//! Poder de skill, mana, resistência e aparo (`Basedef.cpp`/`GetFunc.cpp`).

use super::critico::GeradorMsvc;
use super::dano::limitar_i32;
use super::{CasterDeGolpe, HabilidadeDeGolpe};

/// Teto de nível de `BASE_GetSkillDamage` (`MAX_LEVEL` menos um no port Go).
const MAX_LEVEL_SKILL: i32 = 399;

/// Poder bruto da skill (`BASE_GetSkillDamage(skillnum, mob, weather, weapon)`).
#[must_use]
pub fn skill_base_damage(
    habilidade: &HabilidadeDeGolpe,
    caster: &CasterDeGolpe,
    clima: i32,
) -> i32 {
    let indice = i32::from(habilidade.indice);
    let kind = (indice % 24) / 8 + 1;
    let level = caster.nivel.clamp(0, MAX_LEVEL_SKILL);
    let special = caster.especial_da_arvore(kind);
    let base = habilidade.instance_value;
    let affect = habilidade.affect_value;
    let mut dam: i64 = match habilidade.instance_type {
        0 => match indice {
            11 | 45 => i64::from(special / 10 + affect),
            13 => i64::from(3 * special / 4 + affect),
            41 => i64::from(special / 25 + 2),
            43 => i64::from(special / 3 + affect),
            44 => i64::from(2 * (3 * special / 20 + affect)),
            _ => 0,
        },
        1..=5 => {
            let skind = indice / 8;
            let bruto = if indice == 97 {
                15 * level + base
            } else if caster.classe == 0 && skind == 1 {
                3 * caster.weapon_damage + 3 * caster.forca + level + special + base
            } else if caster.classe == 0 {
                special
                    + base
                    + caster.weapon_damage
                    + level
                    + caster.inteligencia / 4
                    + caster.inteligencia / 40
            } else if matches!(caster.classe, 1 | 2) {
                caster.inteligencia / 30 + caster.inteligencia / 3 + level + base + 2 * special
            } else if caster.classe == 3 {
                3 * caster.weapon_damage + 3 * caster.forca + level / 2 + special + base
            } else {
                0
            };
            let mut dam = i64::from(bruto);
            if clima == 1 {
                if habilidade.instance_type == 2 {
                    dam = 90 * dam / 100;
                }
                if habilidade.instance_type == 5 {
                    dam = 130 * dam / 100;
                }
            } else if clima == 2 && habilidade.instance_type == 3 {
                dam = 120 * dam / 100;
            }
            if (caster.classe != 0 || skind != 1) && caster.classe != 3 {
                dam = i64::from(4 * caster.magia + 100) * dam / 100;
            }
            dam = 5 * dam / 4;
            dam
        }
        6 => i64::from(3 * special / 2 + base),
        11 => i64::from(base),
        _ => i64::from(caster.magia),
    };
    if indice == 79 {
        dam = i64::from(caster.dano_atual) * 180 / 100;
    }
    limitar_i32(dam)
}

/// `BASE_GetManaSpent(skillnum, SaveMana, Special)` (`Basedef.cpp:6071`).
#[must_use]
pub fn mana_spent(base_mana: i32, save_mana: i32, special: i32) -> i32 {
    let gasto = i64::from(base_mana) * i64::from(special / 2 + 100) / 100;
    limitar_i32(i64::from(100 - save_mana) * gasto / 100).max(0)
}

/// `(150 - resist) * dam / 100` para `InstanceType` 1–5.
///
/// `InstanceType` 1 lê `Resist[0]`; 2–5 leem `Resist[InstanceType-2]`. Alvo
/// mob tem a resistência dividida por dois (`target_is_player == false`).
#[must_use]
pub fn skill_resist_scale(
    dam: i32,
    instance_type: u8,
    resistencias: [i16; 4],
    target_is_player: bool,
) -> i32 {
    let r = match instance_type {
        1 => i32::from(resistencias[0]),
        2..=5 => i32::from(resistencias[usize::from(instance_type - 2)]),
        _ => return dam,
    };
    let r = if target_is_player { r } else { r / 2 };
    limitar_i32(i64::from(150 - r) * i64::from(dam) / 100)
}

/// `GetParryRate` (`GetFunc.cpp:686`) em milésimos, limitado a `1..=650`.
#[must_use]
pub fn parry_rate(target_dex: i32, parry_add: i32, attacker_dex: i32, attacker_rsv: i32) -> i32 {
    let add = parry_add.clamp(0, 100);
    let tdex = target_dex.min(1000);
    let parry1 = (target_dex - 1000).clamp(0, 2000);
    let parry2 = (target_dex - 3000).max(0);
    let mut taxa = tdex / 2 + add + parry1 / 4 + parry2 / 8 - attacker_dex;
    if attacker_rsv & 0x20 != 0 {
        taxa += 100;
    }
    if attacker_rsv & 0x80 != 0 {
        taxa += 50;
    }
    if attacker_rsv & 0x200 != 0 {
        taxa += 50;
    }
    taxa.clamp(1, 650)
}

/// `ResolveParry`: `0` acerta; `-3` aparo; `-4` bloqueio baixo com `Rsv 0x200`.
#[must_use]
pub fn resolve_parry(
    rng: &mut GeradorMsvc,
    skill_index: i32,
    parry_rate: i32,
    target_rsv_block: bool,
) -> i32 {
    let taxa = if skill_index == 79 || skill_index == 22 {
        30 * parry_rate / 100
    } else {
        parry_rate
    };
    let roll = rng.intn(1000) as i32 + 1;
    if roll < taxa {
        if target_rsv_block && roll < 100 {
            -4
        } else {
            -3
        }
    } else {
        0
    }
}
