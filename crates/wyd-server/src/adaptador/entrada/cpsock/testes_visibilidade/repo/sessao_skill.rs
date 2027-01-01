//! Implementação de [`RepositorioSkill`] no repositório de teste.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;

use super::RepoClientes;
use crate::dominio::skill_master::DadosDeSkillMaster;
use crate::porta::repositorio_skill::RepositorioSkill;

impl RepositorioSkill for RepoClientes {
    fn dados_de_skill_master(&self, detail: i16) -> Result<Option<DadosDeSkillMaster>, StoreError> {
        self.comercio.dados_de_skill_master(detail)
    }

    fn aplicar_skill(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: AlteracaoDeSkill,
    ) -> Result<(), StoreError> {
        self.gravar_skill(sessao, conta, personagem, &alteracao)
    }
}
