use std::sync::{Arc, Mutex};

use super::*;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint, RelatorioDePosicoes};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, SessionSnapshot};
use wyd_core::porta::persistencia::FalhaDePersistencia;

struct RepositorioFalso {
    erro: Option<StoreError>,
    liberacoes: Mutex<Vec<SessionId>>,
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

    fn carregar_sessao(&self, _sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(None)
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
struct RelatorioFalso {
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

fn servico(repo: Arc<RepositorioFalso>, relatorio: Arc<RelatorioFalso>) -> SessoesDoCanal {
    SessoesDoCanal::com_checkpoint_e_relatorio(
        repo,
        Canal::novo(1, 2).expect("canal"),
        Arc::new(CheckpointFalso),
        relatorio,
    )
}

#[test]
fn liberacao_limpa_entradas_da_sessao_no_relatorio() {
    let repo = Arc::new(RepositorioFalso {
        erro: None,
        liberacoes: Mutex::new(Vec::new()),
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
