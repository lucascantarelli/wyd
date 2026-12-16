//! Caso de uso da sessão persistida do login CPSock.
//!
//! Ordena a resolução da conta pelo login, a abertura da sessão no canal do processo, a seleção
//! de personagem e a liberação no fim da conexão. O adaptador de banco fica atrás da porta
//! [`RepositorioSessao`]; o domínio de login continua decidindo credencial e versão.

use std::fmt;
use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_core::porta::core_repository::StoreError;
use wyd_core::porta::persistencia::FalhaDePersistencia;

use crate::dominio::canal::Canal;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};
use crate::porta::mundo::PresencaNoMundo;
use crate::porta::repositorio_sessao::RepositorioSessao;

mod mundo;

/// Sessão persistida aberta para uma conexão autenticada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessaoAberta {
    /// Identificador da linha em `game.session`.
    pub session_id: SessionId,
    /// Conta dona da sessão resolvida pelo login.
    pub account_id: AccountId,
}

/// Falha ao persistir a sessão de jogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroSessaoPersistida {
    /// Login autenticado não corresponde a uma conta ativa no banco.
    ContaAusente,
    /// A porta de persistência recusou ou não conseguiu concluir a operação.
    Persistencia(StoreError),
    /// O checkpoint explícito do release devolveu falhas de persistência.
    Checkpoint(Vec<FalhaDePersistencia>),
    /// Sessão com personagem selecionado liberada sem checkpoint injetado.
    CheckpointAusente {
        /// Sessão liberada.
        sessao: SessionId,
        /// Personagem selecionado na sessão.
        personagem: CharacterId,
    },
    /// Sessão com personagem selecionado cujo checkpoint não gravou posição.
    CheckpointSemPosicao {
        /// Sessão liberada.
        sessao: SessionId,
        /// Personagem selecionado na sessão.
        personagem: CharacterId,
    },
    /// Falha ao sincronizar a sessão com o mundo do canal.
    Mundo(String),
}

impl fmt::Display for ErroSessaoPersistida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContaAusente => write!(f, "conta ausente no banco"),
            Self::Persistencia(erro) => write!(f, "{erro:?}"),
            Self::Checkpoint(falhas) => {
                write!(f, "checkpoint da sessão: {} falha(s)", falhas.len())
            }
            Self::CheckpointAusente { sessao, personagem } => write!(
                f,
                "checkpoint ausente na sessão {} com personagem {} selecionado",
                sessao.get(),
                personagem.get()
            ),
            Self::CheckpointSemPosicao { sessao, personagem } => write!(
                f,
                "nenhuma posição persistida no checkpoint da sessão {} com personagem {} selecionado",
                sessao.get(),
                personagem.get()
            ),
            Self::Mundo(motivo) => write!(f, "mundo da sessão: {motivo}"),
        }
    }
}

impl std::error::Error for ErroSessaoPersistida {}

impl From<StoreError> for ErroSessaoPersistida {
    fn from(erro: StoreError) -> Self {
        Self::Persistencia(erro)
    }
}

/// Sessões persistidas de um processo de canal.
#[derive(Clone)]
pub struct SessoesDoCanal {
    repositorio: Arc<dyn RepositorioSessao>,
    canal: Canal,
    checkpoint: Option<Arc<dyn CheckpointDeSessao>>,
    relatorio: Option<Arc<dyn RelatorioDePosicoes>>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
}

impl SessoesDoCanal {
    /// Monta o caso de uso com a porta e a identidade do processo.
    #[must_use]
    pub fn nova(repositorio: Arc<dyn RepositorioSessao>, canal: Canal) -> Self {
        Self {
            repositorio,
            canal,
            checkpoint: None,
            relatorio: None,
            presenca: None,
        }
    }

    /// Monta o caso de uso com o checkpoint explícito acionado no release.
    ///
    /// Sem relatório por sessão, o diagnóstico usa a contagem global de `RelatorioCheckpoint`.
    #[must_use]
    pub fn com_checkpoint(
        repositorio: Arc<dyn RepositorioSessao>,
        canal: Canal,
        checkpoint: Arc<dyn CheckpointDeSessao>,
    ) -> Self {
        Self {
            repositorio,
            canal,
            checkpoint: Some(checkpoint),
            relatorio: None,
            presenca: None,
        }
    }

    /// Monta o caso de uso com o checkpoint e o recorte de posições gravadas por sessão.
    #[must_use]
    pub fn com_checkpoint_e_relatorio(
        repositorio: Arc<dyn RepositorioSessao>,
        canal: Canal,
        checkpoint: Arc<dyn CheckpointDeSessao>,
        relatorio: Arc<dyn RelatorioDePosicoes>,
    ) -> Self {
        Self {
            repositorio,
            canal,
            checkpoint: Some(checkpoint),
            relatorio: Some(relatorio),
            presenca: None,
        }
    }

    /// Abre a sessão de login para a conta ativa do login autenticado.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::ContaAusente`] quando o login não tem conta ativa no banco e
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa ou falha.
    pub fn abrir_para_login(
        &self,
        login: &str,
        versao_cliente: i32,
    ) -> Result<SessaoAberta, ErroSessaoPersistida> {
        let conta = self
            .repositorio
            .conta_por_login(login)?
            .ok_or(ErroSessaoPersistida::ContaAusente)?;
        let sessao = self.repositorio.abrir_sessao(
            conta,
            self.canal.group_id(),
            self.canal.channel(),
            versao_cliente,
        )?;
        Ok(SessaoAberta {
            session_id: sessao.session_id,
            account_id: sessao.account_id,
        })
    }

    /// Lista os personagens vivos da conta para preencher o `CNFAccountLogin`.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] com o erro tipado da porta.
    pub fn listar_personagens(
        &self,
        conta: AccountId,
    ) -> Result<Vec<PersonagemResumo>, ErroSessaoPersistida> {
        Ok(self.repositorio.listar_personagens(conta)?)
    }

    /// Seleciona o personagem em uma sessão viva do processo.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] com o erro tipado da porta.
    pub fn selecionar_personagem(
        &self,
        sessao: SessionId,
        personagem: CharacterId,
    ) -> Result<(), ErroSessaoPersistida> {
        let conta = self
            .repositorio
            .carregar_sessao(sessao)?
            .map(|snapshot| snapshot.account_id)
            .ok_or(StoreError::NotFound)?;
        self.repositorio
            .selecionar_personagem(sessao, conta, personagem)?;
        self.entrar_no_mundo(sessao, conta, personagem)?;
        Ok(())
    }

    /// Libera a sessão uma vez com o motivo informado.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] com o erro tipado da porta.
    pub fn liberar_sessao(
        &self,
        sessao: SessionId,
        motivo: ReleaseReason,
    ) -> Result<(), ErroSessaoPersistida> {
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
        let liberacao = self
            .repositorio
            .liberar_sessao(sessao, motivo)
            .map_err(ErroSessaoPersistida::from);
        self.sair_do_mundo(sessao);
        if let Some(relatorio) = &self.relatorio {
            relatorio.limpar_sessao(sessao);
        }
        match (pendente, liberacao) {
            (Some(erro), _) => Err(erro),
            (None, Err(erro)) => Err(erro),
            (None, Ok(())) => Ok(()),
        }
    }

    fn diagnostico(
        &self,
        sessao: SessionId,
        construir: impl FnOnce(SessionId, CharacterId) -> ErroSessaoPersistida,
    ) -> Option<ErroSessaoPersistida> {
        match self.repositorio.carregar_sessao(sessao) {
            Ok(Some(snapshot)) if snapshot.esta_viva() => snapshot
                .character_id
                .map(|personagem| construir(sessao, personagem)),
            Ok(_) => None,
            Err(erro) => Some(ErroSessaoPersistida::Persistencia(erro)),
        }
    }

    /// Verifica se o repositório é o mesmo `Arc` injetado no bootstrap (teste de composição).
    #[cfg(test)]
    pub(crate) fn usa_repositorio(&self, repositorio: &Arc<dyn RepositorioSessao>) -> bool {
        Arc::ptr_eq(&self.repositorio, repositorio)
    }

    /// Verifica se o bootstrap injetou o recorte de posições por sessão (teste de composição).
    #[cfg(test)]
    pub(crate) fn tem_relatorio(&self) -> bool {
        self.relatorio.is_some()
    }

    /// Verifica se o bootstrap injetou a presença de mundo (teste de composição).
    #[cfg(test)]
    pub(crate) fn tem_mundo(&self) -> bool {
        self.presenca.is_some()
    }
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_limpeza;
