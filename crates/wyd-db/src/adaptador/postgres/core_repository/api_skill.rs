//! Operações de skill e bônus de skill do adaptador.

use super::{commit, conteudo_skill, ponte, AdaptadorCore, DadosSkillMasterBanco};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

impl AdaptadorCore {
    /// Soma o custo das skills aprendidas do personagem; `None` sem catálogo completo.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn custo_de_skills_aprendidas(
        &self,
        character_id: CharacterId,
    ) -> Result<Option<i32>, StoreError> {
        ponte::bloquear(conteudo_skill::custo_de_skills_aprendidas(
            &self.pool,
            character_id,
        ))
    }

    /// Sincroniza o `skill_bonus` persistido com o derivado, condicionado ao valor lido.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a escrita falha.
    pub fn sincronizar_skill_bonus(
        &self,
        character_id: CharacterId,
        esperado: i32,
        derivado: i32,
    ) -> Result<(), StoreError> {
        ponte::bloquear(conteudo_skill::sincronizar_skill_bonus(
            &self.pool,
            character_id,
            esperado,
            derivado,
        ))
    }

    /// Lê os requisitos de skill do `ApplyBonus` tipo 2 (`content.item_catalog`/
    /// `content.skill_catalog`), fail-closed.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn dados_de_skill_master(
        &self,
        detail: i16,
    ) -> Result<Option<DadosSkillMasterBanco>, StoreError> {
        ponte::bloquear(conteudo_skill::dados_de_skill_master(&self.pool, detail))
    }

    /// Persiste o aprendizado de skill do `ApplyBonus` tipo 2 em uma transação.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/personagem não confere, o CAS diverge
    /// ou a escrita falha; nada muda em caso de erro.
    pub fn aplicar_skill(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &wyd_core::modelo::skill::AlteracaoDeSkill,
    ) -> Result<(), StoreError> {
        ponte::bloquear(commit::aplicar_skill(
            &self.pool, sessao, conta, personagem, alteracao,
        ))
    }
}
