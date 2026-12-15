//! Barramento de eventos em memória (`C0`).
//!
//! A fila é um `VecDeque`: publicar acrescenta ao fim e drenar devolve na mesma ordem,
//! sem perder eventos.

use std::collections::VecDeque;

use crate::porta::eventos::{Evento, PortaDeEventos};

/// Barramento determinístico que guarda eventos pendentes em memória.
#[derive(Debug, Default)]
pub struct BarramentoEmMemoria {
    pendentes: VecDeque<Evento>,
}

impl BarramentoEmMemoria {
    /// Barramento vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }
}

impl PortaDeEventos for BarramentoEmMemoria {
    fn publicar(&mut self, evento: Evento) {
        self.pendentes.push_back(evento);
    }

    fn drenar(&mut self) -> Vec<Evento> {
        self.pendentes.drain(..).collect()
    }
}
