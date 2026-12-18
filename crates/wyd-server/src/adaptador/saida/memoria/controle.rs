//! Adaptador em memória das portas de fila e auditoria do controle.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use crate::dominio::controle::{Auditoria, Comando};
use crate::porta::controle::{AuditoriaControle, ErroFilaControle, FilaControle};

/// Fila de comandos e trilha de auditoria do processo, em memória.
#[derive(Debug, Default)]
pub struct MemoriaControle {
    pendentes: Mutex<VecDeque<Comando>>,
    disponivel: Condvar,
    auditoria: Mutex<Vec<Auditoria>>,
}

impl FilaControle for MemoriaControle {
    fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle> {
        let mut fila = self
            .pendentes
            .lock()
            .map_err(|_| ErroFilaControle::Indisponivel)?;
        fila.push_back(comando);
        self.disponivel.notify_all();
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

    fn aguardar(&self, prazo: Duration) -> Vec<Comando> {
        let guarda = self
            .pendentes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut guarda = if guarda.is_empty() {
            match self
                .disponivel
                .wait_timeout_while(guarda, prazo, |fila| fila.is_empty())
            {
                Ok((guarda, _)) => guarda,
                Err(poison) => poison.into_inner().0,
            }
        } else {
            guarda
        };
        guarda.drain(..).collect()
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
