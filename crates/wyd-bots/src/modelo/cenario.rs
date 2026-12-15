//! Cenário e perfil de carga (`B2`).
//!
//! O cenário é dado puro: não abre socket nem lê ambiente. A validação pura vive em
//! [`crate::dominio::invariantes`].

/// Perfil de carga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerfilCarga {
    /// Conexões simultâneas.
    pub conexoes: usize,
    /// Duração máxima da rodada em milissegundos.
    pub duracao_ms: u64,
    /// Timeout por conexão em milissegundos.
    pub timeout_ms: u64,
}

impl PerfilCarga {
    /// Perfil de referência: 32 conexões, 2 s, timeout de 1 s.
    #[must_use]
    pub fn referencia() -> Self {
        Self {
            conexoes: 32,
            duracao_ms: 2_000,
            timeout_ms: 1_000,
        }
    }
}

/// Cenário disponível.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cenario {
    /// Prontidão do processo (`/health`, `/ready`).
    QaProcesso,
    /// Carga concorrente.
    Carga(PerfilCarga),
    /// Convivência simultânea.
    Convivencia {
        /// Clientes.
        clientes: usize,
        /// Timeout.
        timeout_ms: u64,
    },
}
