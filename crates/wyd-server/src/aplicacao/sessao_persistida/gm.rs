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

    /// Conta e personagem da sessão viva, para comandos de GM em outro alvo.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn dados_da_sessao(
        &self,
        sessao: SessionId,
    ) -> Result<Option<(AccountId, CharacterId)>, ErroSessaoPersistida> {
        let snapshot = self
            .repositorio
            .carregar_sessao(sessao)
            .map_err(ErroSessaoPersistida::Persistencia)?;
        Ok(snapshot.and_then(|snapshot| {
            if snapshot.esta_viva() {
                snapshot
                    .character_id
                    .map(|personagem| (snapshot.account_id, personagem))
            } else {
                None
            }
        }))
    }

    /// Persiste imediatamente o estado da sessão executando o checkpoint do canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Checkpoint`] quando o checkpoint devolve falhas;
    /// [`ErroSessaoPersistida::CheckpointAusente`] ou `CheckpointSemPosicao` quando não há
    /// checkpoint injetado ou ele não gravou a posição desta sessão.
    pub(crate) fn persistir_gm(&self, sessao: SessionId) -> Result<(), ErroSessaoPersistida> {
        let pendente = match &self.checkpoint {
            Some(checkpoint) => match checkpoint.executar() {
                Ok(relatorio) => {
                    let gravadas = self
                        .relatorio
                        .as_ref()
                        .map_or(relatorio.gravadas, |recorte| {
                            recorte.gravadas_da_sessao(sessao)
                        });
                    if gravadas == 0 {
                        self.diagnostico(sessao, |sessao, personagem| {
                            ErroSessaoPersistida::CheckpointSemPosicao { sessao, personagem }
                        })
                    } else {
                        None
                    }
                }
                Err(falhas) => Some(ErroSessaoPersistida::Checkpoint(falhas)),
            },
            None => self.diagnostico(sessao, |sessao, personagem| {
                ErroSessaoPersistida::CheckpointAusente { sessao, personagem }
            }),
        };
        match pendente {
            Some(erro) => Err(erro),
            None => Ok(()),
        }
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
