//! Relógio de parede concreto para a validade dos tokens de troca de canal.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::porta::relogio::RelogioDeParede;

/// Relógio de parede baseado em `SystemTime`.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelogioDeParedeSistema;

impl RelogioDeParede for RelogioDeParedeSistema {
    fn agora_segundos(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracao| i64::try_from(duracao.as_secs()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }

    fn agora_milissegundos(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracao| u64::try_from(duracao.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    }
}
