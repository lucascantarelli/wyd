//! Compatibilidade da progressão (`S2`).
//!
//! O estado de nível mora em [`crate::modelo::nivel`] e a fórmula em
//! [`crate::dominio::progressao`]; este módulo mantém o caminho público histórico.

pub use crate::dominio::progressao::*;
pub use crate::modelo::nivel::LevelState;
