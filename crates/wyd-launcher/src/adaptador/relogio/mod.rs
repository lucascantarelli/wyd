//! Adaptador de relógio monotônico para a porta [`crate::porta::relogio::Relogio`].

use std::time::Instant;

use crate::porta::relogio::Relogio;

/// Relógio monotônico do sistema (`Instant::now`).
#[derive(Debug, Default, Clone, Copy)]
pub struct RelogioLocal;

impl Relogio for RelogioLocal {
    fn agora(&self) -> Instant {
        Instant::now()
    }
}
