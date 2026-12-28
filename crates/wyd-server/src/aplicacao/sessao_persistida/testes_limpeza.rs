use std::sync::{Arc, Mutex};

use super::*;
use crate::dominio::teleporte::Teleporte;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint, RelatorioDePosicoes};
use crate::porta::mundo::PresencaNoMundo;
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{CharacterSnapshot, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_core::porta::persistencia::FalhaDePersistencia;

pub(super) struct RepositorioFalso {
    erro: Option<StoreError>,
    liberacoes: Mutex<Vec<SessionId>>,
    sessao: Option<SessionSnapshot>,
}

impl RepositorioFalso {
    pub(super) fn sem_sessao() -> Self {
        Self {
            erro: None,
            liberacoes: Mutex::new(Vec::new()),
            sessao: None,
        }
    }
}

impl RepositorioSessao for RepositorioFalso {
    fn conta_por_login(&self, _login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(None)
    }

    fn abrir_sessao(
        &self,
        _conta: AccountId,
        _grupo: i16,
        _canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        Err(StoreError::Unavailable { retryable: false })
    }

    fn selecionar_personagem(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    fn liberar_sessao(&self, sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
        if let Ok(mut liberacoes) = self.liberacoes.lock() {
            liberacoes.push(sessao);
        }
        match &self.erro {
            Some(erro) => Err(erro.clone()),
            None => Ok(()),
        }
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self.sessao.clone().filter(|item| item.session_id == sessao))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, _conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        Ok(Vec::new())
    }
}

struct CheckpointFalso;

impl CheckpointDeSessao for CheckpointFalso {
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        Ok(RelatorioCheckpoint { gravadas: 1 })
    }
}

#[derive(Default)]
pub(super) struct RelatorioFalso {
    limpezas: Mutex<Vec<SessionId>>,
}

impl RelatorioDePosicoes for RelatorioFalso {
    fn gravadas_da_sessao(&self, _sessao: SessionId) -> usize {
        1
    }

    fn limpar_sessao(&self, sessao: SessionId) {
        if let Ok(mut limpezas) = self.limpezas.lock() {
            limpezas.push(sessao);
        }
    }
}

pub(super) fn servico(
    repo: Arc<RepositorioFalso>,
    relatorio: Arc<RelatorioFalso>,
) -> SessoesDoCanal {
    SessoesDoCanal::com_checkpoint_e_relatorio(
        repo,
        Canal::novo(1, 2).expect("canal"),
        Arc::new(CheckpointFalso),
        relatorio,
    )
}

fn snapshot(sessao: SessionId, conta: AccountId) -> SessionSnapshot {
    SessionSnapshot {
        session_id: sessao,
        account_id: conta,
        character_id: None,
        group_id: 1,
        channel: 2,
        client_version: 7662,
        opened_at_ms: 1,
        released_at_ms: None,
        released_reason: None,
    }
}

#[derive(Default)]
struct PresencaFalsa {
    entradas: Mutex<Vec<(SessionId, Ponto)>>,
    saidas: Mutex<Vec<SessionId>>,
}

impl PresencaNoMundo for PresencaFalsa {
    fn entrar(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String> {
        self.entradas
            .lock()
            .expect("entradas")
            .push((sessao, posicao));
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        self.saidas.lock().expect("saídas").push(sessao);
    }

    fn mover(&self, _sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        Ok(destino)
    }

    fn mover_com_velocidade(
        &self,
        _sessao: SessionId,
        destino: Ponto,
        _velocidade: u32,
    ) -> Result<Ponto, String> {
        Ok(destino)
    }

    fn posicao(&self, _sessao: SessionId) -> Result<Ponto, String> {
        Err(String::from("sessão sem entidade no mundo"))
    }

    fn teleportar(&self, _sessao: SessionId, _destino: Ponto) -> Result<Teleporte, String> {
        Err(String::from("teleporte não usado"))
    }
}

#[test]
fn liberacao_limpa_entradas_da_sessao_no_relatorio() {
    let repo = Arc::new(RepositorioFalso {
        erro: None,
        liberacoes: Mutex::new(Vec::new()),
        sessao: None,
    });
    let relatorio = Arc::new(RelatorioFalso::default());
    let servico = servico(Arc::clone(&repo), Arc::clone(&relatorio));
    let sessao = SessionId::novo(7);

    servico
        .liberar_sessao(sessao, ReleaseReason::Disconnect)
        .expect("liberar");

    assert_eq!(repo.liberacoes.lock().expect("lock").as_slice(), &[sessao]);
    assert_eq!(
        relatorio.limpezas.lock().expect("lock").as_slice(),
        &[sessao]
    );
}

#[test]
fn liberacao_com_erro_do_repositorio_ainda_limpa_entradas() {
    let repo = Arc::new(RepositorioFalso {
        erro: Some(StoreError::Unavailable { retryable: false }),
        liberacoes: Mutex::new(Vec::new()),
        sessao: None,
    });
    let relatorio = Arc::new(RelatorioFalso::default());
    let servico = servico(Arc::clone(&repo), Arc::clone(&relatorio));
    let sessao = SessionId::novo(8);

    let erro = servico
        .liberar_sessao(sessao, ReleaseReason::Disconnect)
        .expect_err("erro do repositório");

    assert!(matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::Unavailable { .. })
    ));
    assert_eq!(
        relatorio.limpezas.lock().expect("lock").as_slice(),
        &[sessao]
    );
}

#[test]
fn mover_sem_presenca_injetada_devolve_mundo_ausente() {
    let repo = Arc::new(RepositorioFalso {
        erro: None,
        liberacoes: Mutex::new(Vec::new()),
        sessao: None,
    });
    let servico = servico(repo, Arc::new(RelatorioFalso::default()));
    let erro = servico
        .mover_personagem(SessionId::novo(7), Ponto::novo(1, 2))
        .expect_err("sem presença");
    assert!(
        matches!(erro, ErroSessaoPersistida::Mundo(ref m) if m.contains("mundo ausente")),
        "{erro:?}"
    );
}

#[test]
fn selecao_sem_personagem_na_listagem_nao_entra_no_mundo() {
    let sessao = SessionId::novo(7);
    let conta = AccountId::novo(1);
    let repo = Arc::new(RepositorioFalso {
        erro: None,
        liberacoes: Mutex::new(Vec::new()),
        sessao: Some(snapshot(sessao, conta)),
    });
    let presenca = Arc::new(PresencaFalsa::default());
    let servico = servico(repo, Arc::new(RelatorioFalso::default())).com_mundo(presenca.clone());
    let erro = servico
        .selecionar_personagem(sessao, CharacterId::novo(33))
        .expect_err("personagem fora da listagem");
    assert!(
        matches!(erro, ErroSessaoPersistida::Mundo(ref m) if m.contains("ausente na listagem")),
        "{erro:?}"
    );
    assert!(presenca.entradas.lock().expect("entradas").is_empty());
}

#[test]
fn liberacao_com_erro_do_repositorio_ainda_sai_do_mundo() {
    let sessao = SessionId::novo(8);
    let repo = Arc::new(RepositorioFalso {
        erro: Some(StoreError::Unavailable { retryable: false }),
        liberacoes: Mutex::new(Vec::new()),
        sessao: None,
    });
    let presenca = Arc::new(PresencaFalsa::default());
    let servico = servico(repo, Arc::new(RelatorioFalso::default())).com_mundo(presenca.clone());
    let erro = servico
        .liberar_sessao(sessao, ReleaseReason::Disconnect)
        .expect_err("erro do repositório");
    assert!(matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::Unavailable { .. })
    ));
    assert_eq!(
        presenca.saidas.lock().expect("saídas").as_slice(),
        &[sessao]
    );
}
