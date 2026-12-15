//! Porta de eventos internos (`C0`).
//!
//! Eventos são fatos de domínio sem payload pessoal. A porta preserva a ordem de emissão
//! (FIFO) e não promete entrega assíncrona nem paralelismo de despacho.

use crate::modelo::id::EntityId;

/// Evento de domínio emitido durante uma regra ou tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    /// Assunto estável do evento, sem dados de payload.
    pub assunto: String,
    /// Entidade de origem, quando a regra tiver uma.
    pub origem: Option<EntityId>,
}

/// Porta de publicação de eventos internos.
pub trait PortaDeEventos {
    /// Publica um evento no fim da fila.
    fn publicar(&mut self, evento: Evento);

    /// Remove e devolve os eventos pendentes em ordem de emissão.
    fn drenar(&mut self) -> Vec<Evento>;
}
