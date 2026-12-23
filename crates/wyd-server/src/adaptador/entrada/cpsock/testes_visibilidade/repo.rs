//! Repositório e servidor de teste com clientes em cena no CPSock.

use std::collections::HashMap;
use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;

use super::super::conexao::{Conexao, Escritor};
use super::super::rede::RedeCpsock;
use super::super::testes::{par_tcp, subir_com};
use super::super::testes_movimento::PresencaFalsa;
use super::super::testes_selecao::personagem;
use crate::adaptador::saida::arquivo::contas;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::repositorio_sessao::RepositorioSessao;

#[derive(Clone, Copy)]
struct ClienteDeTeste {
    login: &'static str,
    conta: u64,
    sessao: u64,
    personagem: u64,
    nome: &'static str,
    pos_x: i16,
    pos_y: i16,
}

const DOIS: &[ClienteDeTeste] = &[
    ClienteDeTeste {
        login: "teste01",
        conta: 7,
        sessao: 11,
        personagem: 33,
        nome: "Aprendiz",
        pos_x: 2116,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste02",
        conta: 8,
        sessao: 12,
        personagem: 34,
        nome: "Caçadora",
        pos_x: 2120,
        pos_y: 2100,
    },
];

const CINCO: &[ClienteDeTeste] = &[
    ClienteDeTeste {
        login: "teste01",
        conta: 7,
        sessao: 11,
        personagem: 33,
        nome: "Aprendiz",
        pos_x: 2116,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste02",
        conta: 8,
        sessao: 12,
        personagem: 34,
        nome: "Caçadora",
        pos_x: 2120,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste03",
        conta: 9,
        sessao: 13,
        personagem: 35,
        nome: "Guerreiro",
        pos_x: 2101,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste04",
        conta: 10,
        sessao: 14,
        personagem: 36,
        nome: "Feiticeira",
        pos_x: 2133,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste05",
        conta: 11,
        sessao: 15,
        personagem: 37,
        nome: "Mago",
        pos_x: 1044,
        pos_y: 1724,
    },
];

struct RepoClientes {
    clientes: &'static [ClienteDeTeste],
    divergir: bool,
    listagens: Mutex<HashMap<u64, usize>>,
}

impl RepoClientes {
    fn por_conta(&self, conta: AccountId) -> Option<&ClienteDeTeste> {
        self.clientes
            .iter()
            .find(|cliente| cliente.conta == conta.get())
    }

    fn por_login(&self, login: &str) -> Option<&ClienteDeTeste> {
        self.clientes.iter().find(|cliente| cliente.login == login)
    }

    fn por_sessao(&self, sessao: SessionId) -> Option<&ClienteDeTeste> {
        self.clientes
            .iter()
            .find(|cliente| cliente.sessao == sessao.get())
    }
}

fn snapshot(conta: AccountId, sessao: SessionId) -> SessionSnapshot {
    SessionSnapshot {
        session_id: sessao,
        account_id: conta,
        character_id: None,
        group_id: 1,
        channel: 1,
        client_version: 7662,
        opened_at_ms: 1,
        released_at_ms: None,
        released_reason: None,
    }
}

impl RepositorioSessao for RepoClientes {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(self
            .por_login(login)
            .map(|cliente| AccountId::novo(cliente.conta)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        _grupo: i16,
        _canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        let cliente = self.por_conta(conta).ok_or(StoreError::NotFound)?;
        Ok(snapshot(conta, SessionId::novo(cliente.sessao)))
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        match self.por_conta(conta) {
            Some(cliente)
                if cliente.sessao == sessao.get() && cliente.personagem == personagem.get() =>
            {
                Ok(())
            }
            _ => Err(StoreError::VersionConflict),
        }
    }

    fn liberar_sessao(&self, _sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self
            .por_sessao(sessao)
            .map(|cliente| snapshot(AccountId::novo(cliente.conta), sessao)))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let Some(cliente) = self.por_conta(conta) else {
            return Ok(Vec::new());
        };
        let mut escolhido = personagem(3, cliente.nome, cliente.personagem);
        escolhido.account_id = conta;
        escolhido.pos_x = cliente.pos_x;
        escolhido.pos_y = cliente.pos_y;
        if self.divergir {
            let mut listagens = self.listagens.lock().expect("listagens");
            let contagem = listagens.entry(conta.get()).or_insert(0);
            *contagem += 1;
            if *contagem == 1 {
                escolhido.name = format!("{}V", cliente.nome);
                escolhido.level = 1;
                escolhido.exp = 0;
                escolhido.coin = 0;
                escolhido.hp = 1;
                escolhido.mp = 1;
                escolhido.hp_max = 1;
                escolhido.mp_max = 1;
                escolhido.current_score.level = 1;
                escolhido.current_score.hp = 1;
                escolhido.current_score.max_hp = 1;
                escolhido.equip[0].index = 0;
                escolhido.equip[1].index = 0;
                escolhido.pos_x = 100;
                escolhido.pos_y = 100;
            }
        }
        Ok(vec![escolhido])
    }
}

fn contas_de(clientes: &[ClienteDeTeste]) -> Arc<contas::Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    let texto = clientes
        .iter()
        .map(|cliente| format!("{}:{hash}", cliente.login))
        .collect::<Vec<_>>()
        .join("\n");
    Arc::new(contas::Contas::de_texto(&format!("{texto}\n")).expect("fonte"))
}

fn sessoes_de(
    clientes: &'static [ClienteDeTeste],
    presenca: Arc<PresencaFalsa>,
    divergir: bool,
) -> SessoesDoCanal {
    let repo = Arc::new(RepoClientes {
        clientes,
        divergir,
        listagens: Mutex::new(HashMap::new()),
    });
    SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
    .com_mundo(presenca)
    .com_ponte_de_teleporte(PonteDeTeleporte::DevOnly)
}

fn servidor_com_com_divergencia(
    clientes: &'static [ClienteDeTeste],
    divergir: bool,
) -> (String, Arc<PresencaFalsa>) {
    let presenca = Arc::new(PresencaFalsa::default());
    let sessoes = sessoes_de(clientes, presenca.clone(), divergir);
    let bind = subir_com(contas_de(clientes), Some(Arc::new(sessoes)));
    (bind, presenca)
}

fn servidor_com(clientes: &'static [ClienteDeTeste]) -> (String, Arc<PresencaFalsa>) {
    servidor_com_com_divergencia(clientes, false)
}

pub(super) fn sessoes_com_cinco_clientes(presenca: Arc<PresencaFalsa>) -> SessoesDoCanal {
    sessoes_de(CINCO, presenca, false)
}

pub(super) fn contas_com_cinco_clientes() -> Arc<contas::Contas> {
    contas_de(CINCO)
}

pub(super) fn servidor_com_dois_clientes() -> (String, Arc<PresencaFalsa>) {
    servidor_com(DOIS)
}

pub(super) fn servidor_com_dois_clientes_divergentes() -> (String, Arc<PresencaFalsa>) {
    servidor_com_com_divergencia(DOIS, true)
}

pub(super) fn servidor_com_cinco_clientes() -> (String, Arc<PresencaFalsa>) {
    servidor_com(CINCO)
}

pub(super) fn escritor(stream: TcpStream) -> Escritor {
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let conexao = rede.conexao_de_std(stream, &runtime).expect("conexão");
    Conexao::nova(conexao, 0).escritor()
}

pub(super) fn escritor_falho() -> Escritor {
    let (cliente, servidor) = par_tcp();
    let falho = escritor(servidor);
    falho.encerrar().expect("encerrar escritor falho");
    drop(cliente);
    falho
}

pub(super) fn sem_quadro(stream: &mut TcpStream, contexto: &str) {
    stream.set_nonblocking(true).expect("modo não bloqueante");
    let mut byte = [0u8; 1];
    assert!(
        matches!(stream.read(&mut byte), Err(ref erro) if erro.kind() == ErrorKind::WouldBlock),
        "{contexto}"
    );
}
