//! Porta de métricas do processo usada pelos casos de uso.

/// Contadores do processo observados pela aplicação.
pub trait Metricas: Send + Sync {
    /// Registra uma leitura do status do canal (`serv00.htm`).
    fn registrar_status_servido(&self);

    /// Registra uma verificação de saúde; só falha contabiliza.
    fn registrar_health_verificado(&self, saudavel: bool);
}
