//! Compatibilidade do drop (`S2`).
//!
//! O divisor mora em [`crate::modelo::item`] e a regra em [`crate::dominio::drop`]; este
//! módulo mantém o caminho público histórico.

pub use crate::dominio::drop::*;
pub use crate::modelo::item::SlotDivisor;
