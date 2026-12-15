//! Ambiente local: alvo configurado, relógio do sistema e saída padrão (`B0`).
//!
//! É o adaptador de produção da porta [`PortaDeAmbiente`]; testes podem trocar a porta por
//! um duplo sem abrir socket nem tocar a saída do processo.

use std::time::Instant;

use crate::config::Alvo;
use crate::porta::ambiente::PortaDeAmbiente;

/// Ambiente local dos bots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmbienteLocal {
    alvo: Alvo,
}

impl AmbienteLocal {
    /// Cria o ambiente local com o alvo já validado.
    #[must_use]
    pub fn novo(alvo: Alvo) -> Self {
        Self { alvo }
    }
}

impl PortaDeAmbiente for AmbienteLocal {
    fn alvo(&self) -> Alvo {
        self.alvo
    }

    fn agora(&self) -> Instant {
        Instant::now()
    }

    fn escrever(&self, texto: &str) {
        println!("{texto}");
    }
}
