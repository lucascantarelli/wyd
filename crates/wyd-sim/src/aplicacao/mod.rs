//! Composição de fórmulas em casos de uso (`S2`).
//!
//! A aplicação chama as fórmulas do [`crate::dominio`] na ordem documentada e não
//! conhece IO nem formato de relatório.

pub mod calcular_progressao;
pub mod resolver_ataque;
pub mod resolver_drop;
