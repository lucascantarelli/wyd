//! Infraestrutura do processo: log e métricas concretas.

pub mod log;
pub mod metricas;

pub use log::redigir_linha;
pub use metricas::{RelogioSistema, ServiceMetrics};
