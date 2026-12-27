//! Apoio dos testes de ressincronização do personagem em cena.

use wyd_core::modelo::personagem::PersonagemResumo;

use super::ComercioDeTeste;

impl ComercioDeTeste {
    pub(crate) fn definir_personagem_recarregado(&self, personagem: PersonagemResumo) {
        *self
            .personagem_recarregado
            .lock()
            .expect("personagem_recarregado") = Some(personagem);
    }

    pub(crate) fn personagem_recarregado(&self) -> Option<PersonagemResumo> {
        self.personagem_recarregado
            .lock()
            .expect("personagem_recarregado")
            .clone()
    }
}
