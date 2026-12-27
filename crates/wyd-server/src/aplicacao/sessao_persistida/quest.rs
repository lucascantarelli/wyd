//! Caso de uso da quest do Campo de Treinamento na sessão viva do canal.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::quest::EstadoDaQuest;
use crate::porta::quest::AlteracaoDeQuest;

impl SessoesDoCanal {
    /// Lê o progresso e o tier do personagem em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn estado_da_quest(
        &self,
        personagem: CharacterId,
    ) -> Result<EstadoDaQuest, ErroSessaoPersistida> {
        self.repositorio
            .estado_da_quest(personagem)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Persiste o avanço de etapa e as mudanças de item da quest.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de etapa/item, sessão inválida ou indisponibilidade.
    pub(crate) fn persistir_quest(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: AlteracaoDeQuest,
    ) -> Result<(), ErroSessaoPersistida> {
        self.repositorio
            .aplicar_quest(sessao, conta, personagem, alteracao)
            .map_err(ErroSessaoPersistida::Persistencia)
    }
}
