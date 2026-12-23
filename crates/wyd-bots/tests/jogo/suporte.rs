//! Suporte dos testes de jogo: servidor CPSock real do `wyd-server` em loopback
//! com fonte de contas real e persistência/presença mínimas em memória.

use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_server::adaptador::entrada::cpsock::{atender, Erro};
use wyd_server::adaptador::saida::arquivo::contas::{self, Contas};
use wyd_server::aplicacao::sessao_persistida::SessoesDoCanal;
use wyd_server::dominio::canal::Canal;
use wyd_server::dominio::login::Desfecho;
use wyd_server::dominio::teleporte::Teleporte;
use wyd_server::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint};
use wyd_server::porta::mundo::PresencaNoMundo;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

pub fn contas_de_teste() -> Arc<Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    Arc::new(Contas::de_texto(&format!("teste01:{hash}\n")).expect("fonte"))
}

pub fn personagem(slot: i16, nome: &str, id: u64) -> PersonagemResumo {
    PersonagemResumo {
        character_id: CharacterId::novo(id),
        account_id: AccountId::novo(7),
        slot,
        name: nome.to_owned(),
        class: 3,
        level: 10,
        hp: 100,
        mp: 50,
        hp_max: 100,
        mp_max: 50,
        pos_x: 4,
        pos_y: 5,
        ..PersonagemResumo::default()
    }
}

pub type Desfechos = JoinHandle<Vec<Result<Desfecho, Erro>>>;
pub type ServidorMovimento = (SocketAddr, Desfechos, Arc<PresencaFalsa>);

pub fn servidor_login(esperadas: usize) -> (SocketAddr, Desfechos) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let contas = contas_de_teste();
    let handle = std::thread::spawn(move || {
        let mut desfechos = Vec::with_capacity(esperadas);
        for _ in 0..esperadas {
            let (stream, _) = listener.accept().expect("aceita");
            desfechos.push(atender(stream, contas.as_ref(), None));
        }
        desfechos
    });
    (endereco, handle)
}

pub fn servidor_movimento(
    esperadas: usize,
    personagens: Vec<PersonagemResumo>,
) -> ServidorMovimento {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let contas = contas_de_teste();
    let presenca = Arc::new(PresencaFalsa::default());
    let repo: Arc<dyn RepositorioSessao> = Arc::new(RepoSessao { personagens });
    let sessoes = Arc::new(
        SessoesDoCanal::com_checkpoint(
            repo,
            Canal::novo(1, 1).expect("canal"),
            Arc::new(CheckpointOk) as Arc<dyn CheckpointDeSessao>,
        )
        .com_mundo(Arc::clone(&presenca) as Arc<dyn PresencaNoMundo>),
    );
    let handle = std::thread::spawn(move || {
        let mut desfechos = Vec::with_capacity(esperadas);
        for _ in 0..esperadas {
            let (stream, _) = listener.accept().expect("aceita");
            desfechos.push(atender(stream, contas.as_ref(), Some(sessoes.as_ref())));
        }
        desfechos
    });
    (endereco, handle, presenca)
}

struct RepoSessao {
    personagens: Vec<PersonagemResumo>,
}

impl RepositorioSessao for RepoSessao {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok((login == "teste01").then_some(AccountId::novo(7)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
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

    fn liberar_sessao(&self, _sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok((sessao.get() == 11).then(|| SessionSnapshot {
            session_id: sessao,
            account_id: AccountId::novo(7),
            character_id: None,
            group_id: 1,
            channel: 1,
            client_version: 7662,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        }))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        if conta.get() != 7 {
            return Ok(Vec::new());
        }
        Ok(self.personagens.clone())
    }
}

struct CheckpointOk;

impl CheckpointDeSessao for CheckpointOk {
    fn executar(
        &self,
    ) -> Result<RelatorioCheckpoint, Vec<wyd_core::porta::persistencia::FalhaDePersistencia>> {
        Ok(RelatorioCheckpoint { gravadas: 1 })
    }
}

#[derive(Default)]
pub struct PresencaFalsa {
    pub entradas: Mutex<Vec<(u64, u64, Ponto)>>,
    pub movimentos: Mutex<Vec<(u64, Ponto)>>,
    pub velocidades: Mutex<Vec<u32>>,
    pub saidas: Mutex<Vec<u64>>,
    pub posicoes: Mutex<HashMap<u64, Ponto>>,
}

impl PresencaNoMundo for PresencaFalsa {
    fn entrar(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String> {
        self.entradas
            .lock()
            .expect("entradas")
            .push((sessao.get(), personagem.get(), posicao));
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), posicao);
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        self.saidas.lock().expect("saídas").push(sessao.get());
        self.posicoes
            .lock()
            .expect("posições")
            .remove(&sessao.get());
    }

    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        self.movimentos
            .lock()
            .expect("movimentos")
            .push((sessao.get(), destino));
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), destino);
        Ok(destino)
    }

    fn mover_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, String> {
        self.velocidades
            .lock()
            .expect("velocidades")
            .push(velocidade);
        self.mover(sessao, destino)
    }

    fn posicao(&self, sessao: SessionId) -> Result<Ponto, String> {
        self.posicoes
            .lock()
            .expect("posições")
            .get(&sessao.get())
            .copied()
            .ok_or_else(|| String::from("sessão sem entidade no mundo"))
    }

    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String> {
        let origem = self.posicao(sessao)?;
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), destino);
        Ok(Teleporte { origem, destino })
    }
}
