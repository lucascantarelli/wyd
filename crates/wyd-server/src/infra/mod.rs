//! Infraestrutura do processo: log e métricas concretas.

pub mod log;
pub mod metricas;
pub mod metricas_operacoes;
pub mod relogio;

pub use log::redigir_linha;
pub use metricas::{RelogioSistema, ServiceMetrics};
pub use metricas_operacoes::{MetricasDeOperacoes, OperacaoDeJogo};
pub use relogio::RelogioDeParedeSistema;
