//! Estado visível do membro do party (`RF-PTY-005`): vida e posição para os
//! demais membros do mesmo grupo. O fio `MSG_Party*` fica fora até a captura A1.

use crate::modelo::id::SessionId;
use crate::modelo::posicao::Ponto;

use super::GruposDeParty;

/// Estado do membro que o grupo pode ver: vida atual/máxima e posição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoDoMembro {
    /// HP atual.
    pub hp: i32,
    /// HP máximo.
    pub hp_max: i32,
    /// Posição atual na cena.
    pub posicao: Ponto,
}

impl GruposDeParty {
    /// Outros membros do grupo atual da sessão, em ordem estável e sem a própria sessão.
    #[must_use]
    pub fn outros_membros(&self, sessao: SessionId) -> Vec<SessionId> {
        self.membros_de(sessao)
            .into_iter()
            .filter(|membro| *membro != sessao)
            .collect()
    }
}
