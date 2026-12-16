use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::*;
use crate::porta::checkpoint::RelatorioCheckpoint;
use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::mundo::Mundo;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, SessionSnapshot};
use wyd_core::porta::core_repository::InvariantViolation;
use wyd_core::porta::persistencia::{ErroPersistencia, FalhaDePersistencia};

#[derive(Default)]
struct RepositorioFalso {
    chamadas: Mutex<Vec<String>>,
    conta: Option<AccountId>,
    abertura: Option<Result<SessionSnapshot, StoreError>>,
    sessao: Option<SessionSnapshot>,
    erro: Option<StoreError>,
    personagens: Vec<PersonagemResumo>,
}

impl RepositorioFalso {
    fn chamadas(&self) -> Vec<String> {
        self.chamadas
            .lock()
            .map(|lista| lista.clone())
            .unwrap_or_default()
    }

    fn anotar(&self, chamada: String) {
        if let Ok(mut lista) = self.chamadas.lock() {
            lista.push(chamada);
        }
    }
}

impl RepositorioSessao for RepositorioFalso {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        self.anotar(format!("conta:{login}"));
        Ok(self.conta)
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        self.anotar(format!("abrir:{conta:?}:{grupo}:{canal}:{versao_cliente}"));
        match &self.abertura {
            Some(resultado) => resultado.clone(),
            None => Err(StoreError::Unavailable { retryable: false }),
        }
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        self.anotar(format!(
            "selecionar:{}:{}:{}",
            sessao.get(),
            conta.get(),
            personagem.get()
        ));
        match &self.erro {
            Some(erro) => Err(erro.clone()),
            None => Ok(()),
        }
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        self.anotar(format!("liberar:{}:{motivo:?}", sessao.get()));
        match &self.erro {
            Some(erro) => Err(erro.clone()),
            None => Ok(()),
        }
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        self.anotar(format!("carregar:{}", sessao.get()));
        match &self.erro {
            Some(erro) => Err(erro.clone()),
            None => Ok(self.sessao.clone().filter(|item| item.session_id == sessao)),
        }
    }

    fn carregar_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        self.anotar(format!("personagem:{}:{}", personagem.get(), conta.get()));
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        self.anotar(format!("listar:{}", conta.get()));
        Ok(self.personagens.clone())
    }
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

fn canal() -> Canal {
    Canal::novo(1, 2).expect("canal")
}

fn servico(repo: Arc<RepositorioFalso>) -> SessoesDoCanal {
    SessoesDoCanal::nova(repo as Arc<dyn RepositorioSessao>, canal())
}

#[test]
fn abre_sessao_no_canal_e_versao_do_login() {
    let conta = AccountId::novo(7);
    let repo = Arc::new(RepositorioFalso {
        conta: Some(conta),
        abertura: Some(Ok(snapshot(SessionId::novo(11), conta))),
        ..RepositorioFalso::default()
    });
    let aberta = servico(Arc::clone(&repo))
        .abrir_para_login("teste01", 7662)
        .expect("abre sessão");
    assert_eq!(
        aberta,
        SessaoAberta {
            session_id: SessionId::novo(11),
            account_id: conta,
        }
    );
    assert_eq!(
        repo.chamadas(),
        vec![
            String::from("conta:teste01"),
            format!("abrir:{conta:?}:1:2:7662")
        ]
    );
}

#[test]
fn login_sem_conta_ativa_nao_chama_abertura() {
    let repo = Arc::new(RepositorioFalso::default());
    let erro = servico(Arc::clone(&repo))
        .abrir_para_login("sumido", 7662)
        .expect_err("conta ausente");
    assert_eq!(erro, ErroSessaoPersistida::ContaAusente);
    assert_eq!(erro.to_string(), "conta ausente no banco");
    assert_eq!(repo.chamadas(), vec![String::from("conta:sumido")]);
}

#[test]
fn falha_da_porta_vira_erro_de_persistencia() {
    let erro_porta = StoreError::InvariantViolation(InvariantViolation::AlreadyLive);
    let repo = Arc::new(RepositorioFalso {
        conta: Some(AccountId::novo(7)),
        abertura: Some(Err(erro_porta.clone())),
        ..RepositorioFalso::default()
    });
    let erro = servico(repo)
        .abrir_para_login("teste01", 7662)
        .expect_err("porta recusou");
    assert_eq!(erro, ErroSessaoPersistida::Persistencia(erro_porta));
    assert!(erro.to_string().contains("AlreadyLive"));
}

#[test]
fn seleciona_personagem_com_a_conta_da_sessao() {
    let conta = AccountId::novo(7);
    let repo = Arc::new(RepositorioFalso {
        sessao: Some(snapshot(SessionId::novo(11), conta)),
        ..RepositorioFalso::default()
    });
    servico(Arc::clone(&repo))
        .selecionar_personagem(SessionId::novo(11), CharacterId::novo(33))
        .expect("seleciona");
    assert_eq!(
        repo.chamadas(),
        vec![
            String::from("carregar:11"),
            String::from("selecionar:11:7:33")
        ]
    );
}

#[test]
fn selecao_sem_sessao_retorna_not_found() {
    let repo = Arc::new(RepositorioFalso::default());
    let erro = servico(Arc::clone(&repo))
        .selecionar_personagem(SessionId::novo(99), CharacterId::novo(33))
        .expect_err("sessão ausente");
    assert_eq!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::NotFound)
    );
    assert_eq!(repo.chamadas(), vec![String::from("carregar:99")]);
}

struct CheckpointFalso {
    chamadas: AtomicUsize,
    falhas: Option<Vec<FalhaDePersistencia>>,
    gravadas: usize,
}

impl CheckpointDeSessao for CheckpointFalso {
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        match &self.falhas {
            Some(falhas) => Err(falhas.clone()),
            None => Ok(RelatorioCheckpoint {
                gravadas: self.gravadas,
            }),
        }
    }
}

#[test]
fn liberacao_executa_checkpoint_e_libera_repositorio() {
    let repo = Arc::new(RepositorioFalso::default());
    let checkpoint = Arc::new(CheckpointFalso {
        chamadas: AtomicUsize::new(0),
        falhas: None,
        gravadas: 1,
    });
    let servico = SessoesDoCanal::com_checkpoint(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        canal(),
        Arc::clone(&checkpoint) as Arc<dyn CheckpointDeSessao>,
    );
    servico
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect("libera");
    assert_eq!(checkpoint.chamadas.load(Ordering::SeqCst), 1);
    assert_eq!(repo.chamadas(), vec![String::from("liberar:11:Disconnect")]);
}

#[test]
fn falha_no_checkpoint_ainda_libera_sessao_e_propaga() {
    let mut mundo = Mundo::new();
    let entidade = mundo.spawn(Entidade::default());
    let falhas = vec![FalhaDePersistencia {
        entidade,
        motivo: ErroPersistencia::Indisponivel(String::from("falha falsa")),
    }];
    let repo = Arc::new(RepositorioFalso::default());
    let checkpoint = Arc::new(CheckpointFalso {
        chamadas: AtomicUsize::new(0),
        falhas: Some(falhas.clone()),
        gravadas: 0,
    });
    let servico = SessoesDoCanal::com_checkpoint(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        canal(),
        checkpoint,
    );
    let erro = servico
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect_err("checkpoint falhou");
    assert_eq!(erro, ErroSessaoPersistida::Checkpoint(falhas));
    assert!(erro.to_string().contains("1 falha"));
    assert_eq!(repo.chamadas(), vec![String::from("liberar:11:Disconnect")]);
}

#[test]
fn libera_sessao_com_o_motivo_recebido() {
    let repo = Arc::new(RepositorioFalso::default());
    servico(Arc::clone(&repo))
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect("libera");
    let chamadas = vec![
        String::from("carregar:11"),
        String::from("liberar:11:Disconnect"),
    ];
    assert_eq!(repo.chamadas(), chamadas);
    let falha = StoreError::Unavailable { retryable: false };
    let repo_com_erro = Arc::new(RepositorioFalso {
        erro: Some(falha.clone()),
        ..RepositorioFalso::default()
    });
    let erro = servico(Arc::clone(&repo_com_erro))
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect_err("falha de leitura no diagnóstico propaga");
    assert_eq!(erro, ErroSessaoPersistida::Persistencia(falha));
    assert_eq!(repo_com_erro.chamadas(), chamadas);
}
