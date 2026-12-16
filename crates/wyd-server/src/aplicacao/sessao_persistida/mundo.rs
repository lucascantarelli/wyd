//! Integração do caso de uso de sessão com a presença no mundo do canal.

use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::porta::mundo::PresencaNoMundo;

impl SessoesDoCanal {
    /// Injeta a presença no mundo usada para criar, mover e remover a entidade da sessão.
    #[must_use]
    pub fn com_mundo(mut self, presenca: Arc<dyn PresencaNoMundo>) -> Self {
        self.presenca = Some(presenca);
        self
    }

    /// Aplica um passo ao personagem selecionado e avança a cena do canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o core recusou o passo.
    pub fn mover_personagem(
        &self,
        sessao: SessionId,
        destino: Ponto,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        let presenca = self
            .presenca
            .as_ref()
            .ok_or_else(|| ErroSessaoPersistida::Mundo(String::from("mundo ausente")))?;
        presenca
            .mover(sessao, destino)
            .map_err(ErroSessaoPersistida::Mundo)
    }

    pub(super) fn entrar_no_mundo(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), ErroSessaoPersistida> {
        let Some(presenca) = &self.presenca else {
            return Ok(());
        };
        let resumo = self
            .listar_personagens(conta)?
            .into_iter()
            .find(|item| item.character_id == personagem)
            .ok_or_else(|| {
                ErroSessaoPersistida::Mundo(format!(
                    "personagem {} ausente na listagem",
                    personagem.get()
                ))
            })?;
        presenca
            .entrar(sessao, conta, personagem, resumo.posicao_inicial())
            .map_err(ErroSessaoPersistida::Mundo)
    }

    pub(super) fn sair_do_mundo(&self, sessao: SessionId) {
        if let Some(presenca) = &self.presenca {
            presenca.sair(sessao);
        }
    }
}
