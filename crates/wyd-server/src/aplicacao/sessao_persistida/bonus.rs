//! Caso de uso do `_MSG_ApplyBonus` (tipos 0/1): persiste a alocação em uma transação.

use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::skill::AlteracaoDeSkill;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::skill_master::DadosDeSkillMaster;

impl SessoesDoCanal {
    /// Persiste a alocação de pontos do `ApplyBonus` (tipos 0/1).
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa/falha a escrita.
    pub(crate) fn aplicar_bonus(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &AlteracaoDeBonus,
    ) -> Result<(), ErroSessaoPersistida> {
        self.repositorio
            .aplicar_bonus(sessao, conta, personagem, alteracao.clone())
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Lê os requisitos de skill do `ApplyBonus` tipo 2; ausência é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn dados_de_skill_master(
        &self,
        detalhe: i16,
    ) -> Result<Option<DadosDeSkillMaster>, ErroSessaoPersistida> {
        self.repositorio
            .dados_de_skill_master(detalhe)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Persiste o aprendizado de skill do `ApplyBonus` tipo 2.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa/falha a escrita.
    pub(crate) fn aplicar_skill(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &AlteracaoDeSkill,
    ) -> Result<(), ErroSessaoPersistida> {
        self.repositorio
            .aplicar_skill(sessao, conta, personagem, alteracao.clone())
            .map_err(ErroSessaoPersistida::Persistencia)
    }
}
