//! Porta de entrega da visibilidade de vida e posição do party (`RF-PTY-005`).
//!
//! O fio `MSG_Party*` e o formato do pacote de posição no mini-mapa seguem `H` até a
//! captura A1; a porta transporta o estado de domínio sem payload.

use wyd_core::dominio::party::EstadoDoMembro;
use wyd_core::modelo::id::SessionId;

/// Entrega a membro do mesmo grupo a vida e a posição de outro membro.
pub trait VisibilidadeDeParty: Send + Sync {
    /// Entrega o estado de `de` a `para`, ambos membros do mesmo grupo.
    fn entregar(&self, de: SessionId, para: SessionId, estado: &EstadoDoMembro);
}
