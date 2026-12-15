//! Compatibilidade da validação de quadro local (`N2`).
//!
//! O harness mora em [`crate::validacao`] e o limite em [`crate::modelo::limite`]; este
//! módulo mantém o caminho público histórico.

pub use crate::validacao::{enquadrar, ler_quadro, log_descarte, Quadro, MAX_QUADRO};
