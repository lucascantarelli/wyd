//! Adaptador em memória das portas de fila e auditoria do controle.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::dominio::controle::{Auditoria, Comando};
use crate::porta::controle::{AuditoriaControle, ErroFilaControle, FilaControle};

/// Fila de comandos e trilha de auditoria do processo, em memória.
#[derive(Debug, Default)]
pub struct MemoriaControle {
    pendentes: Mutex<VecDeque<Comando>>,
    auditoria: Mutex<Vec<Auditoria>>,
}

impl FilaControle for MemoriaControle {
    fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle> {
        self.pendentes
            .lock()
            .map_err(|_| ErroFilaControle::Indisponivel)?
            .push_back(comando);
        Ok(())
    }

    fn pendentes(&self) -> usize {
        self.pendentes.lock().map(|fila| fila.len()).unwrap_or(0)
    }

    fn drenar(&self) -> Vec<Comando> {
        self.pendentes
            .lock()
            .map(|mut fila| fila.drain(..).collect())
            .unwrap_or_default()
    }
}

impl AuditoriaControle for MemoriaControle {
    fn registrar(&self, auditoria: Auditoria) {
        if let Ok(mut registros) = self.auditoria.lock() {
            registros.push(auditoria);
        }
    }

    fn listar(&self) -> Vec<Auditoria> {
        self.auditoria
            .lock()
            .map(|registros| registros.clone())
            .unwrap_or_default()
    }
}
