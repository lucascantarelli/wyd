//! Compatibilidade da aritmética (`S2`).
//!
//! A unidade mora em [`crate::modelo::atributos`] e a fórmula em
//! [`crate::dominio::aritmetica`]; este módulo mantém o caminho público histórico.

pub use crate::dominio::aritmetica::{div_round, mul_bps};
pub use crate::modelo::atributos::Bps;
