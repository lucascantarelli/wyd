//! Mudança persistida de `_MSG_ApplyBonus` (`0x0277`), tipos 0 e 1.
//!
//! O domínio do servidor calcula os valores finais; este tipo só carrega o que
//! gravar em `game.character` (`score_bonus`/`special_bonus`),
//! `game.character_scores`, `game.character_special` e `game.character_status`
//! em uma transação, com o valor esperado dos campos de `game.character` para CAS.
//! Fonte: `_MSG_ApplyBonus.cpp` (tipos 0 e 1, commit `08584c4f`).

/// Alteração dos pontos livres e dos atributos/especiais alocados por `ApplyBonus`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlteracaoDeBonus {
    /// `game.character.score_bonus` esperado antes da transação.
    pub score_bonus_expected: i32,
    /// `game.character.score_bonus` depois da transação.
    pub score_bonus_after: i32,
    /// `game.character.special_bonus` esperado antes da transação.
    pub special_bonus_expected: i32,
    /// `game.character.special_bonus` depois da transação.
    pub special_bonus_after: i32,
    /// Valores finais de `base_*`/`current_*` de Str, Int, Dex e Con (tipo 0).
    pub atributos: Option<[i16; 4]>,
    /// Valores finais de `special_1..4` (tipo 1).
    pub especial: Option<[i32; 4]>,
    /// Valores finais de `character_status.hp_max/mp_max` quando INT/CON mudam o máximo.
    pub vida_max: Option<[i32; 2]>,
}
