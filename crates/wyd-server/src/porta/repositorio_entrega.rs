//! Porta do repositório de entrega consumido pelo dreno.
//!
//! O caso de uso não conhece o driver nem o pool: recebe um relatório tipado e um erro sem DSN.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// Resultado de uma passagem do dreno de entrega.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelatorioDreno {
    /// Linhas aplicadas nesta passagem.
    pub applied: u32,
    /// Linhas fechadas como `failed` nesta passagem.
    pub failed: u32,
}

/// Falha do repositório de entrega, já sem DSN nem dado sensível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroEntrega {
    /// O banco ou o commit não confirmaram a operação.
    Indisponivel {
        /// Diagnóstico redigido do adaptador.
        detail: String,
    },
}

impl fmt::Display for ErroEntrega {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Indisponivel { detail } => write!(f, "banco indisponível: {detail}"),
        }
    }
}

impl std::error::Error for ErroEntrega {}

/// Futuro do dreno devolvido pela porta; mantém o trait object-safe.
pub type FuturoDreno<'a> =
    Pin<Box<dyn Future<Output = Result<RelatorioDreno, ErroEntrega>> + Send + 'a>>;

/// Repositório que executa uma passagem do dreno.
pub trait RepositorioEntrega: Send + Sync {
    /// Drena até `lote` linhas pendentes.
    fn drenar<'a>(&'a self, lote: usize) -> FuturoDreno<'a>;
}
