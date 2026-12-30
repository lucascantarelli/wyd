//! Caso de uso dos comandos de GM: flag de teste, papel de staff e persistência.

use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};

use super::{ErroSessaoPersistida, SessoesDoCanal};

impl SessoesDoCanal {
    /// Liga/desliga o processamento dos comandos de GM (`WYD_SERVER_GM_COMMANDS=1`).
    #[must_use]
    pub fn com_gm_habilitado(mut self, habilitado: bool) -> Self {
        self.gm_habilitado = habilitado;
        self
    }

    /// `true` quando os comandos de GM estão habilitados neste processo.
    #[must_use]
    pub fn gm_habilitado(&self) -> bool {
        self.gm_habilitado
    }

    /// `true` quando a conta tem papel `moderator`/`admin` (`game.account.role`).
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura de atributos falha.
    pub(crate) fn equipe_do_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<bool, ErroSessaoPersistida> {
        Ok(self.repositorio.atributos_de_chat(personagem, conta)?.staff)
    }

    /// Aplica um ajuste de GM na sessão viva e persiste em uma transação.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa ou falha.
    pub(crate) fn aplicar_gm(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        ajuste: &GmAjuste,
    ) -> Result<(), ErroSessaoPersistida> {
        if let Some(moeda) = ajuste.coin {
            self.validar_moeda_nao_reservada(sessao, moeda)?;
        }
        self.repositorio
            .aplicar_gm(sessao, conta, personagem, ajuste.clone())
            .map_err(ErroSessaoPersistida::Persistencia)
    }
}
