//! Integração do caso de uso de sessão com a presença no mundo do canal.

use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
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
        self.mover_com_passo(sessao, |presenca| presenca.mover(sessao, destino))
    }

    /// Aplica um passo com a velocidade declarada pelo cliente e avança a cena do canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o core recusou o passo.
    pub fn mover_personagem_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        self.mover_com_passo(sessao, |presenca| {
            presenca.mover_com_velocidade(sessao, destino, velocidade)
        })
    }

    fn mover_com_passo(
        &self,
        sessao: SessionId,
        passo: impl FnOnce(&dyn PresencaNoMundo) -> Result<Ponto, String>,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        let presenca = self.presenca()?;
        let posicao = passo(presenca.as_ref()).map_err(ErroSessaoPersistida::Mundo)?;
        self.atualizar_na_conversa(sessao, posicao);
        Ok(posicao)
    }

    fn presenca(&self) -> Result<&Arc<dyn PresencaNoMundo>, ErroSessaoPersistida> {
        self.presenca
            .as_ref()
            .ok_or_else(|| ErroSessaoPersistida::Mundo(String::from("mundo ausente")))
    }

    pub(super) fn entrar_no_mundo(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<Option<PersonagemResumo>, ErroSessaoPersistida> {
        if self.presenca.is_none() && !self.tem_conversa() {
            return Ok(None);
        }
        let resumo = self
            .listar_personagens(conta)?
            .into_iter()
            .find(|item| item.character_id == personagem)
            .ok_or_else(|| {
                let motivo = format!("personagem {} ausente na listagem", personagem.get());
                if self.presenca.is_some() {
                    ErroSessaoPersistida::Mundo(motivo)
                } else {
                    ErroSessaoPersistida::Conversa(motivo)
                }
            })?;
        if let Some(presenca) = &self.presenca {
            presenca
                .entrar(sessao, conta, personagem, resumo.posicao_inicial())
                .map_err(ErroSessaoPersistida::Mundo)?;
        }
        Ok(Some(resumo))
    }

    pub(super) fn sair_do_mundo(&self, sessao: SessionId) {
        if let Some(presenca) = &self.presenca {
            presenca.sair(sessao);
        }
    }
}
