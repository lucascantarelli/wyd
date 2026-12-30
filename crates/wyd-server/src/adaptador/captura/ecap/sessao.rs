//! Sessão do ECAP: espera o cliente, conecta o peer e retransmite os dois sentidos gravando.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::relatorio;
use super::wydcap::{Resumo, DIR_C2S, DIR_S2C};
use super::{loopback, Comando, Config, Contexto, Erro, Evento};

/// Limite de drenagem depois do EOF de um lado (spec §2).
const LIMITE_DRENAGEM: Duration = Duration::from_secs(5);

/// O que fazer depois de esperar o cliente.
pub(super) enum Espera {
    /// Cliente aceito; a retransmissão começa.
    Cliente(TcpStream),
    /// Sessão encerrada antes de alguém conectar (`stop`, `abort` ou timeout).
    Encerrada(Resumo),
}

/// Como a retransmissão terminou.
pub(super) struct Desfecho {
    /// `stop`, `abort`, `timeout_sessao` ou `timeout_ocioso`.
    pub motivo: String,
    /// Já houve marca `handshake_end`?
    pub handshake: bool,
    /// Ack de `stop`/`abort`, enviado só depois de `fim` e da verificação.
    pub ack: Option<Sender<Resumo>>,
}

enum Bruto {
    Dado(u8, Vec<u8>),
    Eof(u8),
}

/// Aceita exatamente um cliente; sem cliente em `max_sem_cliente`, encerra por timeout.
pub(super) fn esperar_cliente(
    listener: &TcpListener,
    controle: &Receiver<Comando>,
    eventos: &Sender<Evento>,
    ctx: &mut Contexto<'_>,
    cfg: &Config,
) -> Result<Espera, Erro> {
    let (max_sem_cliente, _, _) = Config::limites();
    listener.set_nonblocking(true)?;
    while ctx.inicio.elapsed() < max_sem_cliente {
        if let Some(resumo) = tratar_comando_na_escuta(controle, eventos, ctx, cfg)? {
            return Ok(Espera::Encerrada(resumo));
        }
        match listener.accept() {
            Ok((stream, addr)) => {
                if !loopback(addr.ip()) {
                    let _ = eventos.send(Evento::Erro(format!("E_SECURITY: cliente {addr}")));
                    continue;
                }
                listener.set_nonblocking(false)?;
                // No Windows o socket aceito pode herdar o modo não-bloqueante do listener;
                // `read` devolveria `WouldBlock` e o pump trataria como EOF.
                stream.set_nonblocking(false)?;
                return Ok(Espera::Cliente(stream));
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(Erro::Io(e)),
        }
    }
    let resumo = relatorio::fechar_com_aviso(ctx, cfg, eventos, "timeout", false, "sem_cliente")?;
    Ok(Espera::Encerrada(resumo))
}

/// Comandos recebidos enquanto ainda não há cliente; `Some` quando a sessão terminou ali.
fn tratar_comando_na_escuta(
    controle: &Receiver<Comando>,
    eventos: &Sender<Evento>,
    ctx: &mut Contexto<'_>,
    cfg: &Config,
) -> Result<Option<Resumo>, Erro> {
    while let Ok(cmd) = controle.try_recv() {
        match cmd {
            Comando::Status { responder } => {
                let _ = responder.send(ctx.estado("listening", false));
            }
            Comando::Mark(nome) => {
                // Grava de verdade na escuta: o `ok` do canal de controle não é vazio.
                ctx.gravador.marca(&nome)?;
                let _ = eventos.send(Evento::Marked {
                    name: nome,
                    seq: ctx.gravador.seq(),
                });
            }
            Comando::Abort { responder } => {
                let resumo =
                    relatorio::fechar_com_aviso(ctx, cfg, eventos, "capture_stop", false, "abort")?;
                let _ = responder.send(resumo.clone());
                return Ok(Some(resumo));
            }
            Comando::Stop { responder } => {
                // Sem cliente ainda: encerra já, com `stop`, em vez de esperar os 30 s.
                let _ = eventos.send(Evento::Stopping);
                let resumo =
                    relatorio::fechar_com_aviso(ctx, cfg, eventos, "capture_stop", false, "stop")?;
                let _ = responder.send(resumo.clone());
                return Ok(Some(resumo));
            }
        }
    }
    Ok(None)
}

/// Conecta ao peer e confirma que ele também é loopback.
pub(super) fn abrir_peer(peer_addr: SocketAddr) -> Result<TcpStream, Erro> {
    let peer =
        TcpStream::connect(peer_addr).map_err(|e| Erro::Peer(format!("{peer_addr}: {e}")))?;
    if !loopback(peer.peer_addr().map_err(Erro::Io)?.ip()) {
        return Err(Erro::Seguranca("peer não é loopback".into()));
    }
    Ok(peer)
}

/// Retransmite até `stop`, `abort` ou um dos dois timeouts.
pub(super) fn retransmitir(
    cliente: TcpStream,
    peer: TcpStream,
    controle: &Receiver<Comando>,
    eventos: &Sender<Evento>,
    ctx: &mut Contexto<'_>,
) -> Result<Desfecho, Erro> {
    let (_, max_sessao, max_ocioso) = Config::limites();
    let (tx, rx) = std::sync::mpsc::channel::<Bruto>();
    // Guardas de fechamento: os pumps seguem donos dos sockets, então o laço principal precisa de
    // clones para encerrar os dois lados quando a sessão termina. Sem isto, o peer só descobriria o
    // fim pela ociosidade (120 s) e o teste ficaria pendurado no `join`.
    let cliente_fim = cliente.try_clone()?;
    let peer_fim = peer.try_clone()?;
    let c2 = cliente.try_clone()?;
    let p2 = peer.try_clone()?;
    let parar = Arc::new(AtomicBool::new(false));
    let parar_c2s = Arc::clone(&parar);
    let parar_s2c = Arc::clone(&parar);
    let tx2 = tx.clone();
    let bomba_c2s = std::thread::spawn(move || bombear(c2, p2, DIR_C2S, tx2, parar_c2s));
    let tx3 = tx.clone();
    let bomba_s2c = std::thread::spawn(move || bombear(peer, cliente, DIR_S2C, tx3, parar_s2c));
    drop(tx);

    let resultado = laco_de_retransmissao(&rx, controle, eventos, ctx, max_sessao, max_ocioso);

    // Fecha os dois lados antes do `END`: o cliente e o peer veem EOF, e um peer local encerra na
    // hora em vez de esperar a ociosidade. Os joins valem também para o caminho de erro do laço.
    // No `peer_eof`, o cliente WYD ignora `FD_CLOSE` e só fecha o socket quando `recv` falha;
    // por isso o lado cliente sai com RST (linger 0) em vez de FIN.
    let peer_eof = resultado
        .as_ref()
        .is_ok_and(|desfecho| desfecho.motivo == "peer_eof");
    if peer_eof {
        let _ = socket2::SockRef::from(&cliente_fim).set_linger(Some(Duration::ZERO));
    } else {
        let _ = cliente_fim.shutdown(std::net::Shutdown::Both);
    }
    let _ = peer_fim.shutdown(std::net::Shutdown::Both);
    parar.store(true, Ordering::Relaxed);
    let _ = bomba_c2s.join();
    let _ = bomba_s2c.join();
    resultado
}

fn laco_de_retransmissao(
    rx: &Receiver<Bruto>,
    controle: &Receiver<Comando>,
    eventos: &Sender<Evento>,
    ctx: &mut Contexto<'_>,
    max_sessao: Duration,
    max_ocioso: Duration,
) -> Result<Desfecho, Erro> {
    let mut ultimo_byte = Instant::now();
    let mut desfecho = Desfecho {
        motivo: String::from("stop"),
        handshake: false,
        ack: None,
    };
    let mut inicio_drenagem: Option<Instant> = None;
    while desfecho.ack.is_none() {
        if ctx.inicio.elapsed() > max_sessao {
            desfecho.motivo = "timeout_sessao".into();
            break;
        }
        if inicio_drenagem.is_some_and(|inicio| inicio.elapsed() >= LIMITE_DRENAGEM) {
            desfecho.motivo = "client_eof".into();
            break;
        }
        if ultimo_byte.elapsed() > max_ocioso {
            desfecho.motivo = "timeout_ocioso".into();
            break;
        }
        if tratar_comando_no_proxy(controle, eventos, ctx, &mut desfecho)? {
            break;
        }
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Bruto::Dado(dir, bytes)) => {
                ctx.gravador.dado(dir, &bytes)?;
                ultimo_byte = Instant::now();
            }
            Ok(Bruto::Eof(dir)) => {
                if dir == DIR_C2S {
                    ctx.gravador.marca("client_eof")?;
                    if inicio_drenagem.is_none() {
                        inicio_drenagem = Some(Instant::now());
                    }
                } else {
                    ctx.gravador.marca("peer_eof")?;
                    desfecho.motivo = "peer_eof".into();
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                desfecho.motivo = "error".into();
                break;
            }
        }
    }
    Ok(desfecho)
}

/// Comandos durante a retransmissão; `true` quando a sessão pediu para parar.
fn tratar_comando_no_proxy(
    controle: &Receiver<Comando>,
    eventos: &Sender<Evento>,
    ctx: &mut Contexto<'_>,
    desfecho: &mut Desfecho,
) -> Result<bool, Erro> {
    while let Ok(cmd) = controle.try_recv() {
        match cmd {
            Comando::Status { responder } => {
                let _ = responder.send(ctx.estado("proxying", true));
            }
            Comando::Mark(nome) => {
                ctx.gravador.marca(&nome)?;
                if nome == "handshake_end" {
                    desfecho.handshake = true;
                }
                let _ = eventos.send(Evento::Marked {
                    name: nome,
                    seq: ctx.gravador.seq(),
                });
            }
            Comando::Stop { responder } => {
                let _ = eventos.send(Evento::Stopping);
                desfecho.ack = Some(responder);
                return Ok(true);
            }
            Comando::Abort { responder } => {
                desfecho.motivo = "abort".into();
                desfecho.ack = Some(responder);
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn bombear(
    mut origem: TcpStream,
    mut destino: TcpStream,
    dir: u8,
    tx: Sender<Bruto>,
    parar: Arc<AtomicBool>,
) {
    let _ = origem.set_read_timeout(Some(Duration::from_millis(100)));
    let mut buf = [0u8; 4096];
    loop {
        match origem.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let _ = tx.send(Bruto::Dado(dir, buf[..n].to_vec()));
                if destino.write_all(&buf[..n]).is_err() {
                    break;
                }
                let _ = destino.flush();
            }
            Err(e)
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
                    && !parar.load(Ordering::Relaxed) => {}
            Err(_) => break,
        }
        if parar.load(Ordering::Relaxed) {
            break;
        }
    }
    let _ = tx.send(Bruto::Eof(dir));
    if dir == DIR_C2S {
        let _ = destino.shutdown(std::net::Shutdown::Write);
    }
}
