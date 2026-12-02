//! Orquestração do runner.

pub mod log;
pub mod runner;

pub use log::{Log, Resumo, SemLog};
pub use runner::{run, run_com};
