//! Compatibilidade com o caminho histórico `scenario` (`S4`).
//!
//! A implementação mora em [`crate::cenario`]; este módulo só reexporta a API pública.

pub use crate::cenario::{executar, hash_hex, Cenario, Relatorio, Round};
