//! Componentes de entidade da primeira fatia (`C2`).

use crate::modelo::posicao::Ponto;

/// Componentes de uma entidade na primeira fatia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Entidade {
    /// Posição atual.
    pub posicao: Ponto,
    /// Deslocamento aplicado a cada tick.
    pub deslocamento: Ponto,
    /// Vida restante; zero é "sem vida", não remoção automática nesta fatia.
    pub vida: i32,
}
