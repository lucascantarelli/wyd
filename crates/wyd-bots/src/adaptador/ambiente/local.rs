//! Ambiente local: alvo configurado, relógio do sistema e saída padrão (`B0`/`B3`).
//!
//! Implementa [`PortaDeAmbiente`], [`PortaDeRelogio`] e [`PortaDeSaidaRelatorio`];
//! testes podem trocar cada porta por um dublê sem abrir socket nem tocar a
//! saída do processo.

use std::time::Instant;

use crate::porta::ambiente::{Alvo, PortaDeAmbiente};
use crate::porta::relogio::PortaDeRelogio;
use crate::porta::saida_relatorio::PortaDeSaidaRelatorio;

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

impl PortaDeRelogio for AmbienteLocal {
    fn agora(&self) -> Instant {
        Instant::now()
    }
}

impl PortaDeSaidaRelatorio for AmbienteLocal {
    fn escrever(&self, texto: &str) {
        println!("{texto}");
    }
}

impl PortaDeAmbiente for AmbienteLocal {
    fn alvo(&self) -> Alvo {
        self.alvo
    }
}
