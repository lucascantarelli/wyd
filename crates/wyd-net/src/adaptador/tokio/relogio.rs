//! Relógio monotônico real sobre `Instant` (`N4`).

use std::time::Instant;

use crate::porta::relogio::Relogio;

/// Relógio monotônico em milissegundos desde a criação.
#[derive(Debug, Clone)]
pub struct RelogioTokio {
    origem: Instant,
}

impl RelogioTokio {
    /// Cria o relógio com origem no instante atual.
    #[must_use]
    pub fn novo() -> Self {
        Self {
            origem: Instant::now(),
        }
    }
}

impl Relogio for RelogioTokio {
    fn agora_ms(&self) -> u64 {
        u64::try_from(self.origem.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn relogio_avanca_em_milissegundos_sem_voltar() {
        let relogio = RelogioTokio::novo();
        let primeiro = relogio.agora_ms();
        let segundo = relogio.agora_ms();
        assert!(segundo >= primeiro);
        assert!(segundo < u64::MAX);
    }
}
