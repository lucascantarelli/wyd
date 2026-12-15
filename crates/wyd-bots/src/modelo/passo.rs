//! Passo esperado e passo observado de QA (`B2`).

use crate::modelo::expectativa::Expectativa;

/// Um passo esperado do cenário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passo {
    /// Rota HTTP.
    pub rota: &'static str,
    /// Status esperado.
    pub esperado: u16,
}

impl Passo {
    /// Expectativa tipada deste passo.
    #[must_use]
    pub const fn expectativa(&self) -> Expectativa {
        Expectativa::status(self.esperado)
    }
}

/// Cenário de prontidão do processo.
pub const CENARIO_PROCESSO: [Passo; 2] = [
    Passo {
        rota: "/health",
        esperado: 200,
    },
    Passo {
        rota: "/ready",
        esperado: 200,
    },
];

/// Um passo observado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassoQa {
    /// Rota consultada.
    pub rota: String,
    /// Status esperado.
    pub esperado: u16,
    /// Status recebido, quando houve resposta.
    pub obtido: Option<u16>,
    /// Latência em milissegundos.
    pub latencia_ms: u64,
}
