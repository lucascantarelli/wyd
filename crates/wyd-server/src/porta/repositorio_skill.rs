//! Porta dos dados e do aprendizado de skill do `ApplyBonus` tipo 2.
//!
//! Fica separada de [`super::repositorio_sessao::RepositorioSessao`] para manter
//! cada contrato dentro do teto de 300 linhas; `RepositorioSessao` a herda.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;

use crate::dominio::skill_master::DadosDeSkillMaster;

/// Leitura fail-closed do Skillmaster e gravação do aprendizado em transação.
pub trait RepositorioSkill: Send + Sync {
    /// Lê os requisitos de skill do `ApplyBonus` tipo 2; ausência/desabilitado é `Ok(None)`.
    ///
    /// Dublês sem conteúdo herdam `Ok(None)` (fail-closed).
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a leitura falha.
    fn dados_de_skill_master(
        &self,
        _detail: i16,
    ) -> Result<Option<DadosDeSkillMaster>, StoreError> {
        Ok(None)
    }
    /// Persiste o aprendizado de skill do `ApplyBonus` tipo 2 em uma transação.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a transação recusa ou falha.
    fn aplicar_skill(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _alteracao: AlteracaoDeSkill,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(
            wyd_core::porta::core_repository::InvariantViolation::Other,
        ))
    }
}
