//! Caso de uso de party (`G-04`) sobre a sessão persistida.

use wyd_core::modelo::id::SessionId;

use super::super::{ErroSessaoPersistida, SessoesDoCanal};

impl SessoesDoCanal {
    /// Convida outro jogador para o party do líder (ou cria o grupo no aceite).
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Party`] com a recusa da regra.
    pub fn party_convidar(
        &self,
        de: SessionId,
        para: SessionId,
    ) -> Result<(), ErroSessaoPersistida> {
        let agora = self.agora_ms();
        self.party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .convidar(de, para, agora)
            .map_err(ErroSessaoPersistida::from)
    }

    /// Aceita um convite e devolve o identificador do grupo.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Party`] com a recusa da regra.
    pub fn party_aceitar(
        &self,
        de: SessionId,
        convidado: SessionId,
    ) -> Result<u64, ErroSessaoPersistida> {
        let agora = self.agora_ms();
        let grupo = self
            .party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .aceitar(de, convidado, agora)
            .map_err(ErroSessaoPersistida::from)?;
        self.atualizar_party_no_chat(de, Some(grupo));
        self.atualizar_party_no_chat(convidado, Some(grupo));
        self.anunciar_entrada_no_party(convidado);
        Ok(grupo)
    }

    /// Recusa um convite pendente; devolve `true` quando havia convite.
    pub fn party_recusar(&self, de: SessionId, convidado: SessionId) -> bool {
        let agora = self.agora_ms();
        self.party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recusar(de, convidado, agora)
    }

    /// Remove a sessão do grupo, transferindo a liderança se necessário.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Party`] quando a sessão não está em grupo.
    pub fn party_sair(&self, sessao: SessionId) -> Result<(), ErroSessaoPersistida> {
        let mut party = self
            .party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let membros_antes = party.membros_de(sessao);
        let grupo = party.sair(sessao).map_err(ErroSessaoPersistida::from)?;
        drop(party);
        self.notificar_saida_do_party(sessao, membros_antes, Some(grupo));
        Ok(())
    }

    /// Transfere a liderança do grupo para outro membro.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Party`] com a recusa da regra.
    pub fn party_transferir_lider(
        &self,
        lider: SessionId,
        novo_lider: SessionId,
    ) -> Result<(), ErroSessaoPersistida> {
        self.party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .transferir_lider(lider, novo_lider)
            .map_err(ErroSessaoPersistida::from)
    }

    /// Expulsa um membro do grupo; somente o líder pode.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Party`] com a recusa da regra.
    pub fn party_expulsar(
        &self,
        lider: SessionId,
        alvo: SessionId,
    ) -> Result<(), ErroSessaoPersistida> {
        let mut party = self
            .party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        party
            .expulsar(lider, alvo)
            .map_err(ErroSessaoPersistida::from)?;
        drop(party);
        self.notificar_saida_do_party(alvo, Vec::new(), None);
        Ok(())
    }

    /// Grupo atual da sessão.
    pub fn party_de(&self, sessao: SessionId) -> Option<u64> {
        self.party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .grupo_de(sessao)
    }

    /// Membros do grupo da sessão, incluindo a própria sessão.
    pub fn membros_da_party(&self, sessao: SessionId) -> Vec<SessionId> {
        self.party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .membros_de(sessao)
    }
}
