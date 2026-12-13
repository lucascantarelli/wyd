//! Orquestração do runner.

pub mod eventos;
pub mod executor;

pub use eventos::{Eventos, Resumo, SemEventos};
pub use executor::{executar, run_com};
