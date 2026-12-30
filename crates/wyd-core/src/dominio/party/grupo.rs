//! Grupo em memória de party ().

use std::collections::BTreeSet;

use crate::modelo::id::SessionId;

/// Grupo em memória com líder e membros estáveis por ordem de sessão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoDeParty {
    pub(super) id: u64,
    pub(super) lider: SessionId,
    pub(super) membros: BTreeSet<SessionId>,
}

impl GrupoDeParty {
    /// Identificador do grupo.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Sessão do líder atual.
    #[must_use]
    pub fn lider(&self) -> SessionId {
        self.lider
    }

    /// `true` quando a sessão é membro do grupo.
    #[must_use]
    pub fn contem(&self, sessao: SessionId) -> bool {
        self.membros.contains(&sessao)
    }

    /// Membros do grupo em ordem estável de sessão.
    #[must_use]
    pub fn membros(&self) -> Vec<SessionId> {
        self.membros.iter().copied().collect()
    }

    /// Quantidade de membros.
    #[must_use]
    pub fn tamanho(&self) -> usize {
        self.membros.len()
    }
}
