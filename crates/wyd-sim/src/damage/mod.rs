//! Compatibilidade do dano (`S2`).
//!
//! A entrada mora em [`crate::modelo::dano`] e a fórmula em [`crate::dominio::dano`];
//! este módulo mantém o caminho público histórico.

pub use crate::dominio::dano::*;
pub use crate::modelo::dano::DamageInput;
