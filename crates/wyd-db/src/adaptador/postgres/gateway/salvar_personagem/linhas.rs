//! Tradução do lote público para as linhas que `repo::pg` grava.
//!
//! Cada função aqui é um mapeamento campo a campo, sem decisão: o que vira `UPDATE` e o que fica
//! de fora (como `content_version`, `updated_at` e inventário) é decisão da página dona.

use super::missing_child;
use crate::adaptador::postgres::personagem;
use crate::aplicacao::salvar_personagem::{CharacterSave, SaveError};

/// Linha principal, com a versão esperada do CAS e a posição quando conhecida.
pub(super) fn principal(save: &CharacterSave) -> personagem::CharacterSaveRow {
    personagem::CharacterSaveRow {
        character_id: save.character_id,
        account_id: save.account_id,
        expected_version: save.expected_version,
        level: save.character.level,
        exp: save.character.exp,
        coin: save.character.coin,
        magic: save.character.magic,
        learned_skill_mask: save.character.learned_skill_mask,
        score_bonus: save.character.score_bonus,
        special_bonus: save.character.special_bonus,
        skill_bonus: save.character.skill_bonus,
        critical: save.character.critical,
        save_mana: save.character.save_mana,
        position: save.position,
    }
}

/// Linha de `game.character_status`.
pub(super) fn status(save: &CharacterSave) -> personagem::StatusSaveRow {
    personagem::StatusSaveRow {
        hp: save.status.hp,
        mp: save.status.mp,
        hp_max: save.status.hp_max,
        mp_max: save.status.mp_max,
        pvp_points: save.status.pvp_points,
        regen_hp: save.status.regen_hp,
        regen_mp: save.status.regen_mp,
        resist_fire: save.status.resist_fire,
        resist_ice: save.status.resist_ice,
        resist_thunder: save.status.resist_thunder,
        resist_magic: save.status.resist_magic,
    }
}

/// Linha de `game.character_scores`, base e corrente.
pub(super) fn scores(save: &CharacterSave) -> personagem::ScoresSaveRow {
    personagem::ScoresSaveRow {
        base_ac: save.scores.base_ac,
        base_damage: save.scores.base_damage,
        base_attack_run: save.scores.base_attack_run,
        base_direction: save.scores.base_direction,
        base_chaos_rate: save.scores.base_chaos_rate,
        base_str: save.scores.base_str,
        base_int: save.scores.base_int,
        base_dex: save.scores.base_dex,
        base_con: save.scores.base_con,
        current_ac: save.scores.current_ac,
        current_damage: save.scores.current_damage,
        current_attack_run: save.scores.current_attack_run,
        current_direction: save.scores.current_direction,
        current_chaos_rate: save.scores.current_chaos_rate,
        current_str: save.scores.current_str,
        current_int: save.scores.current_int,
        current_dex: save.scores.current_dex,
        current_con: save.scores.current_con,
    }
}

/// Linha de `game.character_special`.
pub(super) fn especial(save: &CharacterSave) -> personagem::SpecialSaveRow {
    personagem::SpecialSaveRow {
        special_1: save.special.special_1,
        special_2: save.special.special_2,
        special_3: save.special.special_3,
        special_4: save.special.special_4,
    }
}

/// Linha de `game.character_short_skill`.
pub(super) fn atalhos(save: &CharacterSave) -> personagem::ShortSkillSaveRow {
    personagem::ShortSkillSaveRow {
        slot_1: save.short_skill.slot_1,
        slot_2: save.short_skill.slot_2,
        slot_3: save.short_skill.slot_3,
        slot_4: save.short_skill.slot_4,
    }
}

/// Nenhuma linha 1:1 afetada significa personagem sem o registro: é invariante, não sucesso.
pub(super) fn exigir_uma_linha(
    character_id: i64,
    afetadas: u64,
    tabela: &str,
) -> Result<(), SaveError> {
    if afetadas == 0 {
        return Err(missing_child(character_id, tabela));
    }
    Ok(())
}
