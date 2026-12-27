//! Loop de aceitação do CPSock com admissão, log de recusa e uma thread por conexão (`N4`).
//!
//! O aceite roda no runtime Tokio do `wyd-net`; cada conexão admitida atendida em thread
//! própria para que o protocolo bloqueante não prenda workers do runtime. Falha persistente
//! de aceite (por exemplo, descritor esgotado) espera com recuo exponencial limitado entre
//! tentativas; o erro é logado e o laço retoma o aceite quando o erro cessa.

use std::future::Future;
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use wyd_net::adaptador::tokio::{ConexaoTokio, ListenerTokio, RuntimeTokio};
use wyd_net::error::Erro as ErroNet;

use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::login::{Desfecho, Recusa};
use crate::dominio::npc::NpcPronto;
use crate::porta::contas::FonteContas;
use crate::porta::controle::FilaControle;

use super::controle::{iniciar_consumo, CentralDeControle};
use super::rede::RedeCpsock;
use super::resposta::REGISTRO_DA_RECUSA;
use super::servidor::{atender_com_rede, log};
use super::visibilidade::CentralDeCena;
use super::Erro;

const ESPERA_ACEITE_INICIAL: Duration = Duration::from_millis(50);
const ESPERA_ACEITE_MAXIMA: Duration = Duration::from_secs(1);

pub(super) trait Aceitador {
    type Conexao;

    async fn aceitar(&mut self) -> Result<(Self::Conexao, SocketAddr), ErroNet>;
}

impl Aceitador for ListenerTokio {
    type Conexao = ConexaoTokio;

    async fn aceitar(&mut self) -> Result<(ConexaoTokio, SocketAddr), ErroNet> {
        ListenerTokio::aceitar(self).await
    }
}

struct RecuoDeAceite {
    proxima: Duration,
    falhas: u32,
}

impl RecuoDeAceite {
    fn novo() -> Self {
        Self {
            proxima: ESPERA_ACEITE_INICIAL,
            falhas: 0,
        }
    }

    fn falhar(&mut self) -> (u32, Duration) {
        self.falhas = self.falhas.saturating_add(1);
        let espera = self.proxima;
        self.proxima = self.proxima.saturating_mul(2).min(ESPERA_ACEITE_MAXIMA);
        (self.falhas, espera)
    }

    fn recuperar(&mut self) -> u32 {
        let falhas = self.falhas;
        self.falhas = 0;
        self.proxima = ESPERA_ACEITE_INICIAL;
        falhas
    }
}

pub(super) async fn aceitar_em_laco<A, H, P, PF>(
    aceitador: &mut A,
    mut processar: H,
    mut pausar: P,
    mut ao_erro: impl FnMut(&ErroNet, u32, Duration),
    mut ao_recuperar: impl FnMut(u32),
) where
    A: Aceitador,
    H: FnMut(A::Conexao, SocketAddr) -> bool,
    P: FnMut(Duration) -> PF,
    PF: Future<Output = ()>,
{
    let mut recuo = RecuoDeAceite::novo();
    loop {
        match aceitador.aceitar().await {
            Ok((conexao, endereco)) => {
                let falhas = recuo.recuperar();
                if falhas > 0 {
                    ao_recuperar(falhas);
                }
                if !processar(conexao, endereco) {
                    return;
                }
            }
            Err(erro) => {
                let (tentativa, espera) = recuo.falhar();
                ao_erro(&erro, tentativa, espera);
                pausar(espera).await;
            }
        }
    }
}

pub(super) fn campos_aceite_falhou(erro: &ErroNet, tentativa: u32, espera: Duration) -> String {
    format!(
        "result=accept_falhou motivo={erro} tentativa={tentativa} espera_ms={}",
        espera.as_millis()
    )
}

pub(super) fn campos_aceite_recuperado(falhas: u32) -> String {
    format!("result=accept_recuperado falhas={falhas}")
}

pub(super) struct ConteudoCpsock {
    pub(super) npcs: Arc<Vec<NpcPronto>>,
    pub(super) catalogo: Arc<CatalogoDeLoja>,
}

pub(super) fn atender_listener(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
    rede: RedeCpsock,
    conteudo: ConteudoCpsock,
    ao_pronto: impl FnOnce(SocketAddr) -> Result<(), Erro>,
) -> Result<(), Erro> {
    let runtime = RuntimeTokio::novo()?;
    let mut listener = runtime.listener_de_std(listener)?;
    let cena = Arc::new(CentralDeCena::com_npcs_e_catalogo_e_operacoes(
        conteudo.npcs,
        conteudo.catalogo,
        rede.operacoes(),
    ));
    ao_pronto(listener.local_addr()?)?;
    let central = match (sessoes.as_ref(), controle) {
        (Some(sessoes), Some(fila)) => {
            let central = CentralDeControle::nova();
            let (grupo, canal) = (sessoes.canal().group_id(), sessoes.canal().channel());
            iniciar_consumo(fila, Arc::clone(&central), grupo, canal);
            Some(central)
        }
        _ => None,
    };
    let runtime_aceite = runtime.clone();
    runtime.bloquear(async move {
        aceitar_em_laco(
            &mut listener,
            |conexao, endereco| {
                let ip = endereco.ip();
                let permissao = match rede.abrir(ip) {
                    Ok(permissao) => permissao,
                    Err(erro) => {
                        log_recusa(&erro);
                        return true;
                    }
                };
                let contas = Arc::clone(&contas);
                let sessoes = sessoes.clone();
                let central = central.clone();
                let cena = Arc::clone(&cena);
                let rede_conexao = rede.clone();
                let runtime_conexao = runtime_aceite.clone();
                std::thread::spawn(move || {
                    let _permissao = permissao;
                    let conexao = match rede_conexao.conexao(conexao, runtime_conexao) {
                        Ok(conexao) => conexao,
                        Err(erro) => {
                            let erro = Erro::from(erro);
                            log("warn", "login", &format!("result=encerrada motivo={erro}"));
                            return;
                        }
                    };
                    match atender_com_rede(
                        conexao,
                        contas.as_ref(),
                        sessoes.as_deref(),
                        central.as_deref(),
                        Some(cena.as_ref()),
                    ) {
                        Ok(desfecho) => log("info", "login", &resumo(&desfecho)),
                        Err(erro) => {
                            log("warn", "login", &format!("result=encerrada motivo={erro}"))
                        }
                    }
                });
                true
            },
            tokio::time::sleep,
            |erro, tentativa, espera| {
                log(
                    "warn",
                    "login",
                    &campos_aceite_falhou(erro, tentativa, espera),
                );
            },
            |falhas| log("warn", "login", &campos_aceite_recuperado(falhas)),
        )
        .await;
        Ok::<(), Erro>(())
    })
}

fn log_recusa(erro: &ErroNet) {
    match erro {
        ErroNet::Recusa { motivo, maximo } => log(
            "warn",
            "login",
            &format!(
                "result=recusada motivo={} maximo={maximo}",
                motivo.como_str()
            ),
        ),
        outro => log(
            "warn",
            "login",
            &format!("result=recusada motivo=indefinido detalhe={outro}"),
        ),
    }
}

fn resumo(desfecho: &Desfecho) -> String {
    match desfecho {
        Desfecho::Aceita { sessao } => format!("result=aceito account={}", sessao.login()),
        Desfecho::Recusada { login, motivo } => match motivo {
            Recusa::PinIncorreto | Recusa::PinBloqueado => {
                format!(
                    "result=recusado account={login} reason={}",
                    motivo.como_str()
                )
            }
            _ => format!(
                "result=recusado account={login} reason={} texto_cliente={}",
                motivo.como_str(),
                REGISTRO_DA_RECUSA
            ),
        },
    }
}
