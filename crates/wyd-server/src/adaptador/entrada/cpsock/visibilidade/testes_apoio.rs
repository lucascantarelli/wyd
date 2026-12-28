//! Métodos de apoio usados só pelos testes de visibilidade.

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::Action;

use super::{multicast, CentralDeCena};

impl CentralDeCena {
    pub(crate) fn mover_sem_resposta(&self, sessao: SessionId, action: &Action, tick: u32) {
        let _ = multicast::mover(self, sessao, action, tick, || Ok(()));
    }

    /// Aguarda a fila de saída de uma sessão drenar os comandos já enfileirados.
    pub(crate) fn aguardar_fila(&self, sessao: SessionId) {
        let fila = self.trancar().get(&sessao).map(|item| item.fila.clone());
        if let Some(fila) = fila {
            let _ = fila.confirmar().recv();
        }
    }
}
