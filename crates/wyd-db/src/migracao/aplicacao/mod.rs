//! Orquestração do runner.

pub mod eventos;
pub mod executor;

pub use eventos::{Log, Resumo, SemLog};
pub use executor::{run, run_com};
