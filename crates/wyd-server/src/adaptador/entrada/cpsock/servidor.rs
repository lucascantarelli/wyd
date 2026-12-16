//! Listener TCP do CPSock e atendimento de uma conexão de login.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Instant;

use wyd_protocol::payload::auth::AccountLogin;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::PROTOCOL_VERSION;

use crate::aplicacao::autenticar_conta::{self, ErroAutenticacao, PedidoLogin};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::login::Desfecho;
use crate::porta::contas::FonteContas;

use super::leitura::ler_frame;
use super::resposta::{self, REGISTRO_DA_RECUSA};
use super::selecao;
use super::{Erro, JANELA_DE_ERRO, PRAZO_HANDSHAKE};

/// Sobe o listener e atende conexões para sempre, uma thread por conexão.
///
/// Erro de bind volta antes de aceitar qualquer conexão; erro de uma conexão é logado e não
/// derruba o processo.
pub fn servir(
    bind: &str,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
) -> Result<(), Erro> {
    let listener = TcpListener::bind(bind).map_err(Erro::Io)?;
    log_listening(bind, contas.as_ref());
    atender_listener(listener, contas, sessoes)
}

/// Serve um listener já aberto; o bootstrap usa depois de marcar o bind como pronto.
pub fn servir_listener(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
) -> Result<(), Erro> {
    let bind = listener
        .local_addr()
        .map(|endereco| endereco.to_string())
        .unwrap_or_else(|_| String::from("?"));
    log_listening(&bind, contas.as_ref());
    atender_listener(listener, contas, sessoes)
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

fn atender_listener(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
) -> Result<(), Erro> {
    for conexao in listener.incoming() {
        match conexao {
            Ok(stream) => {
                let contas = Arc::clone(&contas);
                let sessoes = sessoes.clone();
                std::thread::spawn(move || {
                    match atender(stream, contas.as_ref(), sessoes.as_deref()) {
                        Ok(desfecho) => log("info", "login", &resumo(&desfecho)),
                        Err(erro) => {
                            log("warn", "login", &format!("result=encerrada motivo={erro}"))
                        }
                    }
                });
            }
            Err(erro) => log(
                "warn",
                "login",
                &format!("result=accept_falhou motivo={erro}"),
            ),
        }
    }
    Ok(())
}

/// Atende **uma** conexão até a recusa, a aceitação ou o fim da sessão.
///
/// Devolve o desfecho do login; conexão que morre no meio volta como [`Erro`].
pub fn atender(
    mut stream: TcpStream,
    contas: &dyn FonteContas,
    sessoes: Option<&SessoesDoCanal>,
) -> Result<Desfecho, Erro> {
    stream.set_read_timeout(Some(PRAZO_HANDSHAKE))?;
    stream.set_nodelay(true).ok();

    let mut init = [0u8; 4];
    stream.read_exact(&mut init)?;
    let recebido = u32::from_le_bytes(init);
    if recebido != INITCODE {
        return Err(Erro::InitCode(recebido));
    }

    let pedido = ler_frame(&mut stream)?;
    if let Some(opcode) = pedido.opcode {
        if opcode != AccountLogin::OPCODE {
            return Err(Erro::Opcode(opcode.wire()));
        }
    }
    let login = AccountLogin::decode_checked(&pedido.pacote)
        .map_err(|erro| Erro::Frame(format!("AccountLogin: {erro}")))?;
    let conta = String::from_utf8_lossy(login.account_name_bytes()).to_string();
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
            let personagens = match (sessoes, aberta) {
                (Some(sessoes), Some(aberta)) => {
                    match sessoes.listar_personagens(aberta.account_id) {
                        Ok(lista) => lista,
                        Err(erro) => {
                            let _ = sessoes.liberar_sessao(
                                aberta.session_id,
                                wyd_core::modelo::sessao::ReleaseReason::Disconnect,
                            );
                            return Err(Erro::Persistencia(erro.to_string()));
                        }
                    }
                }
                _ => Vec::new(),
            };
            let corpo = match resposta::corpo_cnf(sessao.login(), &personagens) {
                Ok(corpo) => corpo,
                Err(erro) => {
                    if let (Some(sessoes), Some(aberta)) = (sessoes, aberta) {
                        let _ = sessoes.liberar_sessao(
                            aberta.session_id,
                            wyd_core::modelo::sessao::ReleaseReason::Disconnect,
                        );
                    }
                    return Err(erro);
                }
            };
            let envio = match resposta::responder_cnf(&mut stream, pedido.key_word, &corpo) {
                Ok(()) => selecao::manter(&mut stream, sessoes, aberta, &personagens),
                Err(erro) => Err(erro),
            };
            let liberacao = match (sessoes, aberta) {
                (Some(sessoes), Some(aberta)) => sessoes
                    .liberar_sessao(
                        aberta.session_id,
                        wyd_core::modelo::sessao::ReleaseReason::Disconnect,
                    )
                    .map_err(|erro| Erro::Persistencia(erro.to_string())),
                _ => Ok(()),
            };
            envio?;
            liberacao?;
            Ok(Desfecho::Aceita { sessao })
        }
        Ok(Desfecho::Recusada { login, motivo }) => {
            resposta::responder_recusa(&mut stream, pedido.key_word)?;
            janela_de_erro(&mut stream);
            Ok(Desfecho::Recusada { login, motivo })
        }
        Err(ErroAutenticacao::Versao(erro)) => Err(Erro::Versao {
            recebida: erro.recebida,
            esperada: erro.esperada,
        }),
        Err(ErroAutenticacao::Sessao(erro)) => Err(Erro::Frame(format!("sessão: {erro}"))),
    }
}

/// Drena o soquete por [`JANELA_DE_ERRO`] sem fechar — o cliente desenha o painel nela.
fn janela_de_erro(stream: &mut TcpStream) {
    let _ = stream.flush();
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(250)));
    let prazo = Instant::now() + JANELA_DE_ERRO;
    let mut lixo = [0u8; 512];
    while Instant::now() < prazo {
        match stream.read(&mut lixo) {
            Ok(0) => break,
            Ok(_) => {}
            Err(erro)
                if matches!(
                    erro.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
}

fn resumo(desfecho: &Desfecho) -> String {
    match desfecho {
        Desfecho::Aceita { sessao } => format!("result=aceito account={}", sessao.login()),
        Desfecho::Recusada { login, motivo } => format!(
            "result=recusado account={login} reason={} texto_cliente={}",
            motivo.como_str(),
            REGISTRO_DA_RECUSA
        ),
    }
}

/// Log estruturado de uma linha, mesmo formato do resto do processo.
pub(super) fn log(nivel: &str, evento: &str, campos: &str) {
    println!("level={nivel} event={evento} {campos}");
}
