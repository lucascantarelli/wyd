//! Listener TCP do CPSock e atendimento de uma conexão de login (`N4`).
//!
//! O socket, os prazos, a taxa e a admissão vivem no `wyd-net` (`porta`, `aplicacao` e
//! `adaptador::tokio`). Aqui ficam o listener, o protocolo CPSock e o ciclo de sessão.

use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::sessao::ReleaseReason;
use wyd_net::adaptador::tokio::{ConexaoDeRede, RuntimeTokio};
use wyd_net::error::Erro as ErroNet;
use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::PROTOCOL_VERSION;

use crate::aplicacao::autenticar_conta::{self, ErroAutenticacao, PedidoLogin};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::login::{normalizar_login, Desfecho, Recusa};
use crate::dominio::troca_canal::{self, EntradaDeToken};
use crate::porta::contas::FonteContas;
use crate::porta::controle::FilaControle;

use super::conexao::Conexao;
use super::controle::{registrar, CentralDeControle};
use super::listener::atender_listener;
use super::rede::RedeCpsock;
use super::resposta;
use super::visibilidade::CentralDeCena;
use super::{pin, selecao, troca};
use super::{Erro, JANELA_DE_ERRO};

/// Sobe o listener e atende conexões para sempre, uma thread por conexão.
///
/// Erro de bind volta antes de aceitar qualquer conexão; erro de uma conexão é logado e não
/// derruba o processo. O perfil medido de `LNET-01` é aplicado por padrão.
pub fn servir(
    bind: &str,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
) -> Result<(), Erro> {
    let listener = TcpListener::bind(bind).map_err(Erro::Io)?;
    servir_listener(listener, contas, sessoes, controle)
}

/// Serve um listener já aberto; o bootstrap usa depois de marcar o bind como pronto.
pub fn servir_listener(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
) -> Result<(), Erro> {
    let rede = RedeCpsock::medido(Arc::new(wyd_net::observability::Metricas::novas()))
        .map_err(Erro::Rede)?;
    servir_listener_com_rede(listener, contas, sessoes, controle, rede)
}

/// Serve um listener com estado de rede e métricas compartilhadas pelo processo.
///
/// A sonda UDP só sobe depois de o TCP ser convertido para o runtime: falha de
/// conversão ou de bind não deixa thread órfã nem loga `listening`.
pub(crate) fn servir_listener_com_rede(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
    rede: RedeCpsock,
) -> Result<(), Erro> {
    let contas_log = Arc::clone(&contas);
    atender_listener(listener, contas, sessoes, controle, rede, move |endereco| {
        let sonda = std::net::UdpSocket::bind(endereco).map_err(Erro::Io)?;
        std::thread::spawn(move || crate::status::servir_sonda_udp(sonda));
        log_listening(&endereco.to_string(), contas_log.as_ref());
        Ok(())
    })
}

fn log_listening(bind: &str, contas: &dyn FonteContas) {
    log(
        "info",
        "login",
        &format!(
            "result=listening bind={bind} contas={} versao={PROTOCOL_VERSION}",
            contas.total()
        ),
    );
}

/// Atende **uma** conexão até a recusa, a aceitação ou o fim da sessão.
///
/// Devolve o desfecho do login; conexão que morre no meio volta como [`Erro`].
pub fn atender(
    stream: TcpStream,
    contas: &dyn FonteContas,
    sessoes: Option<&SessoesDoCanal>,
) -> Result<Desfecho, Erro> {
    let rede = RedeCpsock::medido(Arc::new(wyd_net::observability::Metricas::novas()))?;
    let runtime = RuntimeTokio::novo()?;
    let conexao = rede.conexao_de_std(stream, &runtime)?;
    atender_com_rede(conexao, contas, sessoes, None, None)
}

pub(super) fn atender_com_rede(
    conexao_rede: ConexaoDeRede,
    contas: &dyn FonteContas,
    sessoes: Option<&SessoesDoCanal>,
    central: Option<&CentralDeControle>,
    cena: Option<&CentralDeCena>,
) -> Result<Desfecho, Erro> {
    let mut conexao = Conexao::nova(conexao_rede, 0);
    let mut init = [0u8; 4];
    conexao.ler_exato(&mut init)?;
    let recebido = u32::from_le_bytes(init);
    if recebido != INITCODE {
        return Err(Erro::InitCode(recebido));
    }

    let pedido = conexao.ler_frame()?;
    let escritor = conexao.escritor();
    if let Some(opcode) = pedido.opcode {
        if opcode != AccountLogin::OPCODE {
            return Err(Erro::Opcode(opcode.wire()));
        }
    }
    let login = AccountLogin::decode_checked(&pedido.pacote)
        .map_err(|erro| Erro::Frame(format!("AccountLogin: {erro}")))?;
    let conta = String::from_utf8_lossy(login.account_name_bytes()).to_string();
    let entrada = troca_canal::token_no_campo_zero(&login.zero);
    let sem_token = matches!(entrada, EntradaDeToken::SemToken);
    let (sessao, aberta) = if !sem_token {
        match troca::aceitar_token(&login, &conta, sessoes, entrada)? {
            Some((sessao, aberta)) => (sessao, Some(aberta)),
            None => {
                resposta::responder_recusa(&escritor, pedido.key_word)?;
                janela_de_erro(&mut conexao);
                return Ok(Desfecho::Recusada {
                    login: normalizar_login(&conta),
                    motivo: Recusa::TrocaInvalida,
                });
            }
        }
    } else {
        match autenticar_conta::executar(
            contas,
            PedidoLogin {
                conta: &conta,
                senha: &login.account_password,
                client_version: login.client_version,
            },
            PROTOCOL_VERSION,
        ) {
            Ok(Desfecho::Aceita { sessao }) => {
                let aberta = match sessoes {
                    Some(sessoes) => Some(
                        sessoes
                            .abrir_para_login(sessao.login(), sessao.client_version())
                            .map_err(|erro| Erro::Persistencia(erro.to_string()))?,
                    ),
                    None => None,
                };
                (sessao, aberta)
            }
            Ok(Desfecho::Recusada { login, motivo }) => {
                resposta::responder_recusa(&escritor, pedido.key_word)?;
                janela_de_erro(&mut conexao);
                return Ok(Desfecho::Recusada { login, motivo });
            }
            Err(ErroAutenticacao::Versao(erro)) => {
                return Err(Erro::Versao {
                    recebida: erro.recebida,
                    esperada: erro.esperada,
                })
            }
            Err(ErroAutenticacao::Sessao(erro)) => {
                return Err(Erro::Frame(format!("sessão: {erro}")))
            }
        }
    };
    if let Some(aberta) = aberta.as_ref() {
        log(
            "info",
            "channel",
            &format!(
                "result=canal papel={} source={}",
                aberta.papel.como_str(),
                aberta.origem_papel.como_str()
            ),
        );
    }
    let mut personagens = match (sessoes, aberta.as_ref()) {
        (Some(sessoes), Some(aberta)) => match sessoes.listar_personagens(aberta.account_id) {
            Ok(lista) => lista,
            Err(erro) => {
                let _ = sessoes.liberar_sessao(
                    aberta.session_id,
                    wyd_core::modelo::sessao::ReleaseReason::Disconnect,
                );
                return Err(Erro::Persistencia(erro.to_string()));
            }
        },
        _ => Vec::new(),
    };
    let corpo = match resposta::corpo_cnf(sessao.login(), &personagens) {
        Ok(corpo) => corpo,
        Err(erro) => {
            if let (Some(sessoes), Some(aberta)) = (sessoes, aberta.as_ref()) {
                let _ = sessoes.liberar_sessao(
                    aberta.session_id,
                    wyd_core::modelo::sessao::ReleaseReason::Disconnect,
                );
            }
            return Err(erro);
        }
    };
    let registro = registrar(
        central,
        sessoes.is_some(),
        aberta.as_ref(),
        escritor.clone(),
    );
    let _guarda = cena
        .zip(aberta.as_ref())
        .map(|(cena, aberta)| cena.guardar(aberta.session_id));
    let exigir_pin = sem_token && contas.pin_configurado(sessao.login());
    let mut motivo_pin = None;
    let envio = match resposta::responder_cnf(&escritor, pedido.key_word, &corpo) {
        Ok(()) => match pin::aguardar(&mut conexao, contas, sessao.login(), exigir_pin) {
            Ok(pin::Avanco::Selecao) => selecao::manter(
                &mut conexao,
                sessoes,
                aberta.as_ref(),
                contas,
                &mut personagens,
                cena,
            ),
            Ok(pin::Avanco::Recusado(motivo)) => {
                motivo_pin = Some(motivo);
                Ok(())
            }
            Err(erro) => Err(erro),
        },
        Err(erro) => Err(erro),
    };
    let motivo = match registro.as_ref() {
        Some(registro) if registro.foi_expulsa() => ReleaseReason::Admin,
        _ => ReleaseReason::Disconnect,
    };
    drop(registro);
    let liberacao = match (sessoes, aberta.as_ref()) {
        (Some(sessoes), Some(aberta)) => sessoes
            .liberar_sessao(aberta.session_id, motivo)
            .map_err(|erro| Erro::Persistencia(erro.to_string())),
        _ => Ok(()),
    };
    envio?;
    liberacao?;
    if let Some(motivo) = motivo_pin {
        return Ok(Desfecho::Recusada {
            login: normalizar_login(sessao.login()),
            motivo,
        });
    }
    Ok(Desfecho::Aceita { sessao })
}

/// Drena o soquete por [`JANELA_DE_ERRO`] sem fechar — o cliente desenha o painel nela.
fn janela_de_erro(conexao: &mut Conexao) {
    let prazo = std::time::Instant::now() + JANELA_DE_ERRO;
    let mut lixo = [0u8; 512];
    while std::time::Instant::now() < prazo {
        match conexao.ler_com_prazo(&mut lixo, Duration::from_millis(250)) {
            Ok(0) => break,
            Ok(_) => {}
            Err(ErroNet::Timeout { .. }) => {}
            Err(ErroNet::Io(erro))
                if matches!(
                    erro.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
}

/// Log estruturado de uma linha, mesmo formato do resto do processo.
pub(super) fn log(nivel: &str, evento: &str, campos: &str) {
    println!("level={nivel} event={evento} {campos}");
}
