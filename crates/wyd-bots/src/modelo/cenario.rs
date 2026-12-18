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

/// Cenário de login: feliz (`esperado_aceito`) ou recusa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CenarioLogin {
    /// `true` espera `CNFAccountLogin`; `false` espera `AlreadyPlaying`.
    pub esperado_aceito: bool,
}

/// Cenário de movimento: login, seleção de vaga e um passo `Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CenarioMovimento {
    /// Vaga do personagem na tela de seleção.
    pub slot: i16,
    /// `ClientTick` enviado no passo.
    pub tick: u32,
    /// Destino em X.
    pub destino_x: i16,
    /// Destino em Y.
    pub destino_y: i16,
    /// `true` espera o passo respondido; `false` espera recusa de seleção.
    pub esperado_concluido: bool,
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
