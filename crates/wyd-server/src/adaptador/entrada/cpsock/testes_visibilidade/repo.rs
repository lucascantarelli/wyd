//! Repositório e servidor de teste com clientes em cena no CPSock.

use std::collections::HashMap;
use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;

use super::super::conexao::{Conexao, Escritor};
use super::super::rede::RedeCpsock;
use super::super::testes::{par_tcp, subir_com};
use super::super::testes_movimento::PresencaFalsa;
use crate::adaptador::saida::arquivo::contas;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::repositorio_sessao::RepositorioSessao;

mod arch;
mod clientes;
mod combate;
mod comercio;
mod recarga;
mod sessao;
mod sessao_apoio;

use clientes::{ClienteDeTeste, CINCO, DOIS};
pub(super) use combate::{
    servidor_de_combate_com_cena, servidor_de_combate_com_comercio,
    servidor_de_combate_com_habilidades, servidor_de_combate_com_mobs,
    servidor_de_combate_com_mobs_e_observadores, servidor_de_combate_com_observador,
    servidor_de_combate_com_observador_e_presenca, servidor_de_combate_com_portao_hp,
    servidor_de_combate_dois_com_rede, servidor_de_combate_tres_com_portao_hp,
};
pub(super) type RegistroDeHp = Arc<Mutex<Vec<(u64, u64, i32)>>>;

struct EstadoDoPortaoDeHp {
    hp_bloqueado: Option<i32>,
    bloquear_proximo: bool,
    entrou: Option<std::sync::mpsc::Sender<()>>,
    entrou_valor: Option<std::sync::mpsc::Sender<i32>>,
    liberar: Option<std::sync::mpsc::Receiver<()>>,
}

pub(crate) struct PortaoDeHp {
    estado: Mutex<EstadoDoPortaoDeHp>,
}

pub(crate) fn bloquear_primeiro_hp(
    hp: i32,
) -> (
    Arc<PortaoDeHp>,
    std::sync::mpsc::Receiver<()>,
    std::sync::mpsc::Sender<()>,
) {
    let (entrou, espera_entrada) = std::sync::mpsc::channel();
    let (liberar, espera_liberacao) = std::sync::mpsc::channel();
    (
        Arc::new(PortaoDeHp {
            estado: Mutex::new(EstadoDoPortaoDeHp {
                hp_bloqueado: Some(hp),
                bloquear_proximo: false,
                entrou: Some(entrou),
                entrou_valor: None,
                liberar: Some(espera_liberacao),
            }),
        }),
        espera_entrada,
        liberar,
    )
}

pub(crate) fn bloquear_proxima_gravacao() -> (
    Arc<PortaoDeHp>,
    std::sync::mpsc::Receiver<i32>,
    std::sync::mpsc::Sender<()>,
) {
    let (entrou, espera_entrada) = std::sync::mpsc::channel();
    let (liberar, espera_liberacao) = std::sync::mpsc::channel();
    (
        Arc::new(PortaoDeHp {
            estado: Mutex::new(EstadoDoPortaoDeHp {
                hp_bloqueado: None,
                bloquear_proximo: true,
                entrou: None,
                entrou_valor: Some(entrou),
                liberar: Some(espera_liberacao),
            }),
        }),
        espera_entrada,
        liberar,
    )
}

impl PortaoDeHp {
    pub(super) fn antes_de_gravar(&self, hp: i32) {
        let (aviso, aviso_valor, espera) = {
            let mut estado = self
                .estado
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let bloqueado = estado.bloquear_proximo || estado.hp_bloqueado == Some(hp);
            if !bloqueado {
                return;
            }
            estado.bloquear_proximo = false;
            estado.hp_bloqueado = None;
            (
                estado.entrou.take(),
                estado.entrou_valor.take(),
                estado.liberar.take(),
            )
        };
        if let Some(aviso) = aviso {
            let _ = aviso.send(());
        }
        if let Some(aviso) = aviso_valor {
            let _ = aviso.send(hp);
        }
        if let Some(espera) = espera {
            let _ = espera.recv();
        }
    }
}
pub(super) use comercio::{
    servidor_com_dois_clientes_com_npcs, servidor_com_dois_clientes_com_npcs_e_bau,
    servidor_com_dois_clientes_com_npcs_e_bau_e_personagem,
    servidor_com_dois_clientes_com_npcs_e_comercio, servidor_com_equipe_e_comercio,
    ComercioDeTeste,
};

struct RepoClientes {
    clientes: &'static [ClienteDeTeste],
    divergir: bool,
    listagens: Mutex<HashMap<u64, usize>>,
    comercio: Arc<ComercioDeTeste>,
    iniciais: HashMap<u64, PersonagemResumo>,
    hp: RegistroDeHp,
    portao_hp: Option<Arc<PortaoDeHp>>,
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

fn contas_de(clientes: &[ClienteDeTeste]) -> Arc<contas::Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    let texto = clientes
        .iter()
        .map(|cliente| format!("{}:{hash}", cliente.login))
        .collect::<Vec<_>>()
        .join("\n");
    Arc::new(contas::Contas::de_texto(&format!("{texto}\n")).expect("fonte"))
}

fn sessoes_de_com_mapa(
    clientes: &'static [ClienteDeTeste],
    presenca: Arc<PresencaFalsa>,
    divergir: bool,
    comercio: Arc<ComercioDeTeste>,
    iniciais: HashMap<u64, PersonagemResumo>,
    hp: RegistroDeHp,
    portao_hp: Option<Arc<PortaoDeHp>>,
) -> SessoesDoCanal {
    let repo = Arc::new(RepoClientes {
        clientes,
        divergir,
        listagens: Mutex::new(HashMap::new()),
        comercio,
        iniciais,
        hp,
        portao_hp,
    });
    SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
    .com_mundo(presenca)
    .com_ponte_de_teleporte(PonteDeTeleporte::DevOnly)
}

fn sessoes_de_com(
    clientes: &'static [ClienteDeTeste],
    presenca: Arc<PresencaFalsa>,
    divergir: bool,
    comercio: Arc<ComercioDeTeste>,
    inicial: Option<PersonagemResumo>,
) -> SessoesDoCanal {
    let iniciais = inicial
        .map(|personagem| (personagem.account_id.get(), personagem))
        .into_iter()
        .collect();
    let hp = Arc::new(Mutex::new(Vec::new()));
    sessoes_de_com_mapa(clientes, presenca, divergir, comercio, iniciais, hp, None)
}

fn sessoes_de(
    clientes: &'static [ClienteDeTeste],
    presenca: Arc<PresencaFalsa>,
    divergir: bool,
) -> SessoesDoCanal {
    sessoes_de_com(
        clientes,
        presenca,
        divergir,
        Arc::new(ComercioDeTeste::default()),
        None,
    )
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
