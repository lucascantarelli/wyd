//! Porta de relógio dos bots (`B3`).
//!
//! A aplicação mede latência por esta porta; o adaptador local usa o relógio do
//! sistema e os testes podem usar um relógio fixo sem `sleep`.

use std::time::Instant;

/// Relógio monotônico usado para medir latência.
pub trait PortaDeRelogio: Send + Sync {
    /// Instante atual do relógio.
    fn agora(&self) -> Instant;
}
