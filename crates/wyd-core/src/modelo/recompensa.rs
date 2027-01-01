//! Recompensa ao matar (`SaveCharacterReward`): EXP, nível, ouro e drops.
//!
//! Também transporta a penalidade de morte (`G-03`): EXP reduzida sem queda de
//! nível (`PKDrop` desligado na referência; a mochila não muda) e a mudança de
//! chaos/streaks (`cp`, `CurKill`, `TotKill`) aplicada junto da morte.
//!
//! O core transporta o CAS esperado/resultante; o servidor calcula os valores
//! pelas fórmulas puras do `wyd-sim` e o `wyd-db` grava tudo na mesma transação.

use crate::modelo::personagem::ItemResumo;

/// Mudança de um slot da mochila (`Carry[64]`) no abate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarryItemChange {
    /// Slot da mochila (`0`–`63`); o banco usa `16 + slot`.
    pub slot: u8,
    /// Item que deve existir no slot antes; `None` exige slot vazio.
    pub expected_item: Option<ItemResumo>,
    /// Item que deve existir no slot depois; `None` remove o item.
    pub after_item: Option<ItemResumo>,
}

/// Mudança de um slot de equipamento (`Equip[16]`) na morte/respawn.
///
/// No banco o slot usa o mesmo índice (`0`–`15`); `after_item` `None` remove a
/// linha do slot (limpeza do item).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipItemChange {
    /// Slot de equipamento (`0`–`15`).
    pub slot: u8,
    /// Item que deve existir no slot antes; `None` exige slot vazio.
    pub expected_item: Option<ItemResumo>,
    /// Item que deve existir no slot depois; `None` remove o item.
    pub after_item: Option<ItemResumo>,
}

/// Mudança de chaos e streaks persistidos em `game.character_chaos`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChaosSave {
    /// `cp` lido antes da operação (`-75..=75`).
    pub cp_expected: i16,
    /// `cp` depois da operação (`-75..=75`).
    pub cp_after: i16,
    /// `CurKill` lido antes da operação (`0..=200`).
    pub cur_kill_expected: u8,
    /// `CurKill` depois da operação (`0..=200`).
    pub cur_kill_after: u8,
    /// `TotKill` lido antes da operação (`0..=32767`).
    pub tot_kill_expected: u16,
    /// `TotKill` depois da operação (`0..=32767`).
    pub tot_kill_after: u16,
}

impl ChaosSave {
    /// `true` quando algum campo de chaos ou streak muda.
    #[must_use]
    pub fn mudou(&self) -> bool {
        self.cp_after != self.cp_expected
            || self.cur_kill_after != self.cur_kill_expected
            || self.tot_kill_after != self.tot_kill_expected
    }
}

/// Bônus de nível persistido junto da recompensa de abate (Mortal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BonusDeNivel {
    /// `game.character.score_bonus` esperado antes da operação.
    pub score_bonus_expected: i32,
    /// `game.character.score_bonus` depois da operação.
    pub score_bonus_after: i32,
    /// `game.character.special_bonus` esperado antes da operação.
    pub special_bonus_expected: i32,
    /// `game.character.special_bonus` depois da operação.
    pub special_bonus_after: i32,
    /// `game.character.skill_bonus` esperado antes da operação.
    pub skill_bonus_expected: i32,
    /// `game.character.skill_bonus` depois da operação.
    pub skill_bonus_after: i32,
    /// `game.character_scores.base_ac` esperado antes da operação.
    pub base_ac_expected: i32,
    /// `game.character_scores.base_ac` depois da operação.
    pub base_ac_after: i32,
    /// `game.character_scores.current_ac` esperado antes da operação.
    pub current_ac_expected: i32,
    /// `game.character_scores.current_ac` depois da operação.
    pub current_ac_after: i32,
}

/// Recompensa atômica de um abate: EXP/nível/ouro do personagem e drops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterRewardSave {
    /// EXP cumulativa lida antes da operação.
    pub exp_expected: i64,
    /// EXP cumulativa depois da operação; pode ser menor que a esperada na penalidade de morte.
    pub exp_after: i64,
    /// Nível lido antes do abate (`1`–`400`, 1-based do banco).
    pub level_expected: i32,
    /// Nível depois do abate (`1`–`400`, 1-based do banco).
    pub level_after: i32,
    /// Moeda lida antes do abate.
    pub coin_expected: i64,
    /// Moeda depois do abate.
    pub coin_after: i64,
    /// Drops concedidos, um por slot de mochila.
    pub items: Vec<CarryItemChange>,
    /// Mudança de equipamento aplicada na mesma transação (item de morte 753/1726);
    /// `None` quando não há.
    pub equip: Option<EquipItemChange>,
    /// Mudança de CP/streaks aplicada na mesma transação; `None` quando não há.
    pub chaos: Option<ChaosSave>,
    /// Bônus de nível Mortal; `None` sem subida ou em tier fora do escopo.
    pub bonus_de_nivel: Option<BonusDeNivel>,
}
