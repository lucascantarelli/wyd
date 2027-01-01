//! Alteração persistida de `_MSG_ApplyBonus` (`0x0277`) tipo 2 (aprender skill).
//!
//! O domínio do servidor calcula os valores finais; este tipo carrega o que
//! gravar em `game.character` (`learned_skill_mask`, `skill_bonus` e `coin`),
//! em `game.character_scores` correntes e em `game.character_skill` na mesma
//! transação, com o valor esperado dos campos de `game.character` para CAS.
//! Fonte: `_MSG_ApplyBonus.cpp` (tipo 2, commit `08584c4f`).

use crate::modelo::personagem::ScoreResumo;

/// Alteração do aprendizado de skill da classe pelo Skillmaster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlteracaoDeSkill {
    /// `game.character.learned_skill_mask` esperado antes da transação.
    pub learned_skill_mask_expected: i64,
    /// `game.character.learned_skill_mask` depois da transação.
    pub learned_skill_mask_after: i64,
    /// `game.character.skill_bonus` esperado antes da transação.
    pub skill_bonus_expected: i32,
    /// `game.character.skill_bonus` depois da transação.
    pub skill_bonus_after: i32,
    /// `game.character.coin` esperado antes da transação.
    pub coin_expected: i64,
    /// `game.character.coin` depois da transação (`0..=50.000.000` a menos no 8º/16º/24º slot).
    pub coin_after: i64,
    /// Índice da skill aprendida (`Detail - 5000`, `0..=95`).
    pub skill_index: i16,
    /// Maestria gravada em `game.character_skill` (`300`).
    pub mastery: i16,
    /// Score corrente recalculado (Fase 2).
    pub current_score: ScoreResumo,
}
