//! Dados de skill master configuráveis no repositório de teste.

use wyd_core::porta::core_repository::StoreError;

use super::ComercioDeTeste;
use crate::dominio::skill_master::DadosDeSkillMaster;

impl ComercioDeTeste {
    pub(crate) fn definir_skill_master(&self, detail: i16, dados: DadosDeSkillMaster) {
        self.skills_master
            .lock()
            .expect("skills_master")
            .insert(detail, dados);
    }

    pub(crate) fn dados_de_skill_master(
        &self,
        detail: i16,
    ) -> Result<Option<DadosDeSkillMaster>, StoreError> {
        Ok(self
            .skills_master
            .lock()
            .expect("skills_master")
            .get(&detail)
            .copied())
    }
}
