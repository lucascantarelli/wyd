//! Compatibilidade do limite por sessão e por IP (`N2`).
//!
//! A regra pura mora em [`crate::dominio::taxa`]; este módulo mantém o caminho público
//! histórico para chamadores e testes.

pub use crate::dominio::taxa::{ConexoesPorIp, LimiteTaxa};
