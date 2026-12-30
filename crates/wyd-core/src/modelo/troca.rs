//! Tipos da troca de itens e ouro entre dois jogadores (`G-06`).
//!
//! A sessão de troca é estado de sessão; a persistência move linhas de
//! `game.character_item` e `game.character.coin` dos dois personagens na mesma
//! transação, usando os CAS esperados/resultantes abaixo.

use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::recompensa::CarryItemChange;

/// Lado de um personagem na transferência atômica da troca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LadoDaTroca {
    /// Sessão viva que selecionou o personagem.
    pub sessao: SessionId,
    /// Conta dona da sessão e do personagem.
    pub conta: AccountId,
    /// Personagem participante.
    pub personagem: CharacterId,
    /// Moeda lida antes da troca.
    pub moeda_esperada: i64,
    /// Moeda depois da troca.
    pub moeda_depois: i64,
    /// Mudanças de slot da mochila (`0`–`63`, banco `16 + slot`); cada uma
    /// confere o item esperado e grava o resultante (ou remove quando `None`).
    pub itens: Vec<CarryItemChange>,
}

/// Transferência atômica dos dois lados de uma troca confirmada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrocaEntrePersonagens {
    /// Primeiro lado da troca.
    pub a: LadoDaTroca,
    /// Segundo lado da troca.
    pub b: LadoDaTroca,
}
