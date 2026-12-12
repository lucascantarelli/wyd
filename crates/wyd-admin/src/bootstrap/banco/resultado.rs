//! Resultado comum das ações que usam `ops.idempotency_record`.
//!
//! A ação que executa devolve sua resposta tipada; o replay devolve o status e
//! o corpo já gravados, sem reexecutar escrita nem auditoria.

/// Resultado de uma ação executada ou de um replay idempotente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAcao<T> {
    /// A ação executou e foi auditada.
    Executada(T),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}
