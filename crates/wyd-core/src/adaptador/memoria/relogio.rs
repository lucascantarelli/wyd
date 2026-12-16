//! Relógio determinístico em memória (`C4`).
//!
//! O valor vive em `Cell` para que a leitura da porta (`&self`) não dependa de relógio
//! real. Testes e simulação avançam o instante explicitamente.

use std::cell::Cell;

use crate::porta::relogio::Relogio;

/// Relógio em memória com instante controlado por quem o compõe.
#[derive(Debug, Clone, Default)]
pub struct RelogioEmMemoria {
    agora_ms: Cell<u64>,
}

impl RelogioEmMemoria {
    /// Relógio começando em zero.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    /// Relógio começando no instante dado.
    #[must_use]
    pub fn em(instante_ms: u64) -> Self {
        Self {
            agora_ms: Cell::new(instante_ms),
        }
    }

    /// Define o instante atual.
    pub fn definir_ms(&self, instante_ms: u64) {
        self.agora_ms.set(instante_ms);
    }

    /// Acrescenta `delta_ms` ao instante, saturando no máximo de `u64`.
    pub fn avancar_ms(&self, delta_ms: u64) {
        self.agora_ms
            .set(self.agora_ms.get().saturating_add(delta_ms));
    }
}

impl Relogio for RelogioEmMemoria {
    fn agora_ms(&self) -> u64 {
        self.agora_ms.get()
    }
}
