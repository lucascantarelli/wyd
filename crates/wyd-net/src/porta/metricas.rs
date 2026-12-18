//! Porta de métricas do transporte (`RF-NET-007`, `N3`).

use crate::error::MotivoDeRecusa;

/// Contadores observáveis de conexão, bytes, erro e recusa.
pub trait Metricas: Send + Sync + std::fmt::Debug {
    /// Uma conexão admitida.
    fn conexao_aberta(&self);
    /// Uma conexão encerrada.
    fn conexao_fechada(&self);
    /// Bytes recebidos do cliente.
    fn bytes_entrada(&self, bytes: u64);
    /// Bytes enviados ao cliente.
    fn bytes_saida(&self, bytes: u64);
    /// Erro classificado.
    fn erro(&self);
    /// Timeout classificado.
    fn timeout(&self);
    /// Recusa com motivo estável.
    fn recusa(&self, motivo: MotivoDeRecusa);
    /// Quadro malformado descartado.
    fn malformado(&self);
}
