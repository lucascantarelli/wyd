use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use std::io::{Read, Write};

use super::testes::{
    contas_de_teste, frame_character_login, frame_login, ler_resposta, par_tcp, subir_com, trocar,
};
use super::{atender, Erro};
use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::canal::Canal;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint};
use crate::porta::repositorio_sessao::RepositorioSessao;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_core::porta::persistencia::FalhaDePersistencia;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::opcode::Opcode;

struct SessaoFalsa {
    conta: AccountId,
    abertura: Result<(), StoreError>,
    aviso: Mutex<Option<mpsc::Sender<String>>>,
    sessao: Option<SessionSnapshot>,
    personagens: Vec<PersonagemResumo>,
}

impl RepositorioSessao for SessaoFalsa {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok((login == "teste01").then_some(self.conta))
    }
    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        self.abertura.clone()?;
        Ok(SessionSnapshot {
            session_id: SessionId::novo(11),
            account_id: conta,
            character_id: None,
            group_id: grupo,
            channel: canal,
            client_version: versao_cliente,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        })
    }
    fn selecionar_personagem(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
    ) -> Result<(), StoreError> {
        Ok(())
    }
    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        if let Ok(mut guarda) = self.aviso.lock() {
            if let Some(aviso) = guarda.take() {
                let _ = aviso.send(format!("{}:{motivo:?}", sessao.get()));
            }
        }
        Ok(())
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
        Ok(self.personagens.clone())
    }
}

fn sessoes_falsas(
    abertura: Result<(), StoreError>,
) -> (Arc<SessoesDoCanal>, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(SessaoFalsa {
        conta: AccountId::novo(7),
        abertura,
        aviso: Mutex::new(Some(tx)),
        sessao: None,
        personagens: Vec::new(),
    });
    let canal = Canal::novo(1, 1).expect("canal");
    (Arc::new(SessoesDoCanal::nova(repo, canal)), rx)
}

struct CheckpointFalso {
    chamadas: Arc<AtomicUsize>,
    gravadas: usize,
}

impl CheckpointDeSessao for CheckpointFalso {
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        Ok(RelatorioCheckpoint {
            gravadas: self.gravadas,
        })
    }
}

#[test]
fn release_do_login_aciona_o_checkpoint_da_sessao() {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(SessaoFalsa {
        conta: AccountId::novo(7),
        abertura: Ok(()),
        aviso: Mutex::new(Some(tx)),
        sessao: None,
        personagens: Vec::new(),
    });
    let contador = Arc::new(AtomicUsize::new(0));
    let sessoes = Arc::new(SessoesDoCanal::com_checkpoint(
        repo,
        Canal::novo(1, 1).expect("canal"),
        Arc::new(CheckpointFalso {
            chamadas: Arc::clone(&contador),
            gravadas: 1,
        }) as Arc<dyn CheckpointDeSessao>,
    ));
    let bind = subir_com(contas_de_teste(), Some(sessoes));
    let (_, opcode, _) = trocar(&bind, frame_login("teste01", "teste1234"));
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    let evento = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("liberação da sessão no fim da conexão");
    assert_eq!(evento, "11:Disconnect");
    assert_eq!(contador.load(Ordering::SeqCst), 1);
}

#[test]
fn login_aceito_abre_e_libera_sessao_persistida() {
    let (sessoes, liberacao) = sessoes_falsas(Ok(()));
    let bind = subir_com(contas_de_teste(), Some(sessoes));
    let (_, opcode, _) = trocar(&bind, frame_login("teste01", "teste1234"));
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    let evento = liberacao
        .recv_timeout(Duration::from_secs(5))
        .expect("liberação da sessão no fim da conexão");
    assert_eq!(evento, "11:Disconnect");
}

#[test]
fn falha_ao_abrir_sessao_impede_cnf() {
    let (sessoes, _) = sessoes_falsas(Err(StoreError::Unavailable { retryable: true }));
    let contas = contas_de_teste();
    let (mut cliente, servidor) = par_tcp();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    cliente
        .write_all(&INITCODE.to_le_bytes())
        .expect("initcode");
    cliente
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let erro = atender(servidor, contas.as_ref(), Some(sessoes.as_ref()))
        .expect_err("persistência falhou");
    let texto = erro.to_string();
    assert!(matches!(erro, Erro::Persistencia(_)), "erro: {erro:?}");
    assert_eq!(
        texto.matches("persistência de sessão").count(),
        1,
        "{texto}"
    );
    let mut sonda = [0u8; 1];
    assert_eq!(
        cliente.read(&mut sonda).expect("leitura"),
        0,
        "abertura falha fecha sem CNF"
    );
}

fn snapshot_selecionado() -> SessionSnapshot {
    SessionSnapshot {
        session_id: SessionId::novo(11),
        account_id: AccountId::novo(7),
        character_id: Some(CharacterId::novo(33)),
        group_id: 1,
        channel: 1,
        client_version: 7662,
        opened_at_ms: 1,
        released_at_ms: None,
        released_reason: None,
    }
}

fn sessao_com_personagem() -> Arc<SessaoFalsa> {
    Arc::new(SessaoFalsa {
        conta: AccountId::novo(7),
        abertura: Ok(()),
        aviso: Mutex::new(None),
        sessao: Some(snapshot_selecionado()),
        personagens: Vec::new(),
    })
}

#[test]
fn release_com_personagem_sem_checkpoint_deixa_diagnostico_explicito() {
    let sessoes = SessoesDoCanal::nova(sessao_com_personagem(), Canal::novo(1, 1).expect("canal"));
    let erro = sessoes
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect_err("sem checkpoint deve falhar");
    assert!(
        matches!(erro, ErroSessaoPersistida::CheckpointAusente { .. }),
        "erro: {erro:?}"
    );
    assert!(erro.to_string().contains("checkpoint ausente"));
    assert!(erro.to_string().contains("personagem 33"));
}

#[test]
fn release_com_personagem_sem_posicao_no_checkpoint_deixa_diagnostico_explicito() {
    let checkpoint = Arc::new(CheckpointFalso {
        chamadas: Arc::new(AtomicUsize::new(0)),
        gravadas: 0,
    });
    let sessoes = SessoesDoCanal::com_checkpoint(
        sessao_com_personagem(),
        Canal::novo(1, 1).expect("canal"),
        checkpoint,
    );
    let erro = sessoes
        .liberar_sessao(SessionId::novo(11), ReleaseReason::Disconnect)
        .expect_err("sem posição deve falhar");
    assert!(
        matches!(erro, ErroSessaoPersistida::CheckpointSemPosicao { .. }),
        "erro: {erro:?}"
    );
    assert!(erro.to_string().contains("nenhuma posição persistida"));
    assert!(erro.to_string().contains("personagem 33"));
}

#[test]
fn release_sem_posicao_chega_como_erro_de_persistencia_no_cpsock() {
    let checkpoint = Arc::new(CheckpointFalso {
        chamadas: Arc::new(AtomicUsize::new(0)),
        gravadas: 0,
    });
    let sessoes = Arc::new(SessoesDoCanal::com_checkpoint(
        sessao_com_personagem(),
        Canal::novo(1, 1).expect("canal"),
        checkpoint,
    ));
    let contas = contas_de_teste();
    let (mut cliente, servidor) = par_tcp();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    cliente
        .write_all(&INITCODE.to_le_bytes())
        .expect("initcode");
    cliente
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let handle =
        std::thread::spawn(move || atender(servidor, contas.as_ref(), Some(sessoes.as_ref())));
    let mut head = [0u8; 12];
    cliente.read_exact(&mut head).expect("CNF recebido");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut resto = vec![0u8; size.saturating_sub(12)];
    cliente.read_exact(&mut resto).expect("corpo do CNF");
    cliente
        .write_all(&frame_character_login(0, 0))
        .expect("CharacterLogin");
    let (opcode, _) = ler_resposta(&mut cliente);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    drop(cliente);
    let erro = handle
        .join()
        .expect("thread do login")
        .expect_err("release sem posição deve falhar");
    match erro {
        Erro::Persistencia(msg) => {
            assert!(msg.contains("nenhuma posição persistida"), "{msg}");
            assert!(msg.contains("personagem 33"), "{msg}");
        }
        outro => panic!("esperado Erro::Persistencia, veio {outro:?}"),
    }
}
