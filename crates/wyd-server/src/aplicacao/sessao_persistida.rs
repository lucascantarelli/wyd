//! Caso de uso da sessão persistida do login CPSock.
//!
//! Ordena a resolução da conta pelo login, a abertura da sessão no canal do processo, a seleção
//! de personagem e a liberação no fim da conexão. O adaptador de banco fica atrás da porta
//! [`RepositorioSessao`]; o domínio de login continua decidindo credencial e versão.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::dominio::party::EstadoDoMembro;
use wyd_core::modelo::id::{CharacterId, SessionId};
use wyd_core::modelo::sessao::ReleaseReason;

use crate::dominio::canal::Canal;
use crate::dominio::canal_regras::PapelDoCanal;
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};
use crate::porta::conversa::ConversaNoCanal;
use crate::porta::mundo::{CenaDePersonagens, PresencaNoMundo};
use crate::porta::party::VisibilidadeDeParty;
use crate::porta::relogio::RelogioDeParede;
use crate::porta::repositorio_sessao::RepositorioSessao;

mod arch;
mod bonus;
mod comercio;
mod conversa;
mod erros;
mod gm;
mod habilidades;
mod mundo;
mod personagem;
mod quest;
mod social;
mod troca;

pub use erros::{ErroSessaoPersistida, SessaoAberta};
pub use social::ResultadoDaTroca;
use troca::erro_de_abertura;
pub use troca::TrocaEmitida;

/// Sessões persistidas de um processo de canal.
#[derive(Clone)]
pub struct SessoesDoCanal {
    repositorio: Arc<dyn RepositorioSessao>,
    canal: Canal,
    checkpoint: Option<Arc<dyn CheckpointDeSessao>>,
    relatorio: Option<Arc<dyn RelatorioDePosicoes>>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
    cena: Arc<OnceLock<Arc<dyn CenaDePersonagens>>>,
    conversa: Option<Arc<dyn ConversaNoCanal>>,
    party: Arc<Mutex<wyd_core::dominio::party::GruposDeParty>>,
    visibilidade_party: Option<Arc<dyn VisibilidadeDeParty>>,
    estados_party: Arc<Mutex<HashMap<SessionId, EstadoDoMembro>>>,
    trocas: Arc<Mutex<wyd_core::dominio::troca::Trocas>>,
    pub(super) ponte_teleporte: PonteDeTeleporte,
    pub(super) chave_troca: Option<Arc<str>>,
    pub(super) papel_sobrescrito: Option<PapelDoCanal>,
    pub(super) gm_habilitado: bool,
    pub(super) relogio: Option<Arc<dyn RelogioDeParede>>,
    attack_runs: Arc<Mutex<HashMap<SessionId, u8>>>,
    pub(super) habilidades: Arc<OnceLock<CatalogoDeHabilidades>>,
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
            cena: Arc::new(OnceLock::new()),
            conversa: None,
            party: Arc::new(Mutex::new(wyd_core::dominio::party::GruposDeParty::novo())),
            visibilidade_party: None,
            estados_party: Arc::new(Mutex::new(HashMap::new())),
            trocas: Arc::new(Mutex::new(wyd_core::dominio::troca::Trocas::novo())),
            ponte_teleporte: PonteDeTeleporte::Desligada,
            chave_troca: None,
            papel_sobrescrito: None,
            gm_habilitado: false,
            relogio: None,
            attack_runs: Arc::new(Mutex::new(HashMap::new())),
            habilidades: Arc::new(OnceLock::new()),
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
            cena: Arc::new(OnceLock::new()),
            conversa: None,
            party: Arc::new(Mutex::new(wyd_core::dominio::party::GruposDeParty::novo())),
            visibilidade_party: None,
            estados_party: Arc::new(Mutex::new(HashMap::new())),
            trocas: Arc::new(Mutex::new(wyd_core::dominio::troca::Trocas::novo())),
            ponte_teleporte: PonteDeTeleporte::Desligada,
            chave_troca: None,
            papel_sobrescrito: None,
            gm_habilitado: false,
            relogio: None,
            attack_runs: Arc::new(Mutex::new(HashMap::new())),
            habilidades: Arc::new(OnceLock::new()),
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
        let mut sessoes = Self::com_checkpoint(repositorio, canal, checkpoint);
        sessoes.relatorio = Some(relatorio);
        sessoes
    }

    /// Abre a sessão de login para a conta ativa do login autenticado.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::ContaAusente`] quando o login não tem conta ativa no banco,
    /// [`ErroSessaoPersistida::CanalRecusado`] quando o canal recusa a entrada e
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa ou falha.
    pub fn abrir_para_login(
        &self,
        login: &str,
        versao_cliente: i32,
    ) -> Result<SessaoAberta, ErroSessaoPersistida> {
        let (conta, regras, origem) = self.resolver_conta_e_canal(login)?;
        let sessao = self
            .repositorio
            .abrir_sessao(
                conta,
                self.canal.group_id(),
                self.canal.channel(),
                versao_cliente,
            )
            .map_err(erro_de_abertura)?;
        Ok(SessaoAberta {
            session_id: sessao.session_id,
            account_id: sessao.account_id,
            login: login.trim().to_ascii_lowercase(),
            slot_permitido: None,
            papel: regras.papel,
            origem_papel: origem,
        })
    }

    /// Canal deste processo.
    #[must_use]
    pub fn canal(&self) -> Canal {
        self.canal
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
        self.desconectar_social(sessao);
        self.sair_da_conversa(sessao);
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

    /// `attack_run` do personagem em cena nesta sessão; 0 quando ainda não selecionado.
    pub(crate) fn attack_run_da_sessao(&self, sessao: SessionId) -> u8 {
        self.attack_runs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&sessao)
            .copied()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_arch;
#[cfg(test)]
mod testes_arch_repo;
#[cfg(test)]
mod testes_limpeza;
#[cfg(test)]
mod testes_social;
#[cfg(test)]
mod testes_social_party;
#[cfg(test)]
mod testes_social_troca;
#[cfg(test)]
mod testes_teleporte;
