//! Ajustes persistidos dos comandos de GM (ferramenta de teste).
//!
//! O domínio do servidor decide o comando e os valores finais; este tipo carrega
//! somente os campos que mudam para o adaptador PostgreSQL aplicar em uma
//! transação, sem regra de jogo nem SQL.

use crate::modelo::personagem::ItemResumo;

/// Mudança de item em um slot persistido de `game.character_item`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmMudancaDeItem {
    /// Slot persistido (`0`–`79`; equipamento `0..=15`, mochila `16..=79`).
    pub slot: u8,
    /// Item esperado antes da mudança (`None` exige slot vazio).
    pub expected: Option<ItemResumo>,
    /// Item depois da mudança (`None` remove o slot).
    pub after: Option<ItemResumo>,
}

/// Conjunto de campos absolutos aplicados pelos comandos `/gm set` e `/gm item`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GmAjuste {
    /// Nível (`1..=400`).
    pub level: Option<i32>,
    /// Experiência cumulativa.
    pub exp: Option<i64>,
    /// Moeda do personagem.
    pub coin: Option<i64>,
    /// Magia.
    pub magic: Option<i32>,
    /// Máscara de skills aprendidas.
    pub learned_skill_mask: Option<i64>,
    /// Pontos de score livres.
    pub score_bonus: Option<i32>,
    /// Pontos de especial livres.
    pub special_bonus: Option<i32>,
    /// Pontos de skill livres.
    pub skill_bonus: Option<i32>,
    /// Crítico.
    pub critical: Option<i16>,
    /// Save mana.
    pub save_mana: Option<i16>,
    /// HP atual (já limitado ao máximo).
    pub hp: Option<i32>,
    /// MP atual (já limitado ao máximo).
    pub mp: Option<i32>,
    /// Força (base e corrente).
    pub strength: Option<i16>,
    /// Inteligência (base e corrente).
    pub intelligence: Option<i16>,
    /// Destreza (base e corrente).
    pub dexterity: Option<i16>,
    /// Constituição (base e corrente).
    pub constitution: Option<i16>,
    /// Armadura (base e corrente).
    pub ac: Option<i32>,
    /// Dano (base e corrente).
    pub damage: Option<i32>,
    /// Velocidade de corrida (base e corrente).
    pub attack_run: Option<i16>,
    /// Especiais completos do personagem.
    pub special: Option<[i32; 4]>,
    /// Chaos points (`CP-75` persistido).
    pub cp: Option<i16>,
    /// Mudança de item no inventário/equipamento.
    pub item: Option<GmMudancaDeItem>,
}

impl GmAjuste {
    /// `true` quando nenhum campo muda.
    #[must_use]
    pub fn vazio(&self) -> bool {
        self == &Self::default()
    }
}
