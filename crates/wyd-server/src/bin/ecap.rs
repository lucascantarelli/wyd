//! Binário `wyd-capture-endpoint` — processo do ECAP (`endpoint-de-captura.md` §3).
//!
//! Escuta só em `127.0.0.1`, grava `capture.wydcap` e fala com a CLI por JSONL em stdin/stdout.
//! Não é `EPROD`: banner e `mode=capture` deixam claro que não é o servidor de jogo. Com
//! `--events <arquivo>` cada linha do fluxo de eventos também vai para o arquivo, que sobrevive ao
//! `start` da CLI.

use std::io::{BufRead, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use wyd_server::capture::{capturar, Comando, Config, Estado, Evento, Resumo};

/// Espera máxima pela resposta de `status` no canal de controle.
const ESPERA_STATUS: Duration = Duration::from_secs(2);
/// Espera máxima pelo ack de `stop`/`abort`, que só chega depois do `END`.
const ESPERA_ENCERRAMENTO: Duration = Duration::from_secs(10);
/// Espera máxima por uma linha de comando de um cliente do canal de controle.
const ESPERA_COMANDO: Duration = Duration::from_secs(5);

fn arg(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn ok_json() -> String {
    "{\"event\":\"ok\"}".to_string()
}

fn encerrado_json() -> String {
    "{\"event\":\"status\",\"state\":\"closed\"}".to_string()
}

fn sem_ack_json() -> String {
    "{\"event\":\"timeout\",\"message\":\"sem ack de encerramento\"}".to_string()
}

/// Abre o arquivo de eventos em modo append, criando a pasta da sessão.
fn abrir_eventos(caminho: &Path) -> Option<std::fs::File> {
    if let Some(pai) = caminho.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .ok()
}

/// Resposta de `status`: o estado vivo da sessão no instante da consulta.
fn status_json(e: &Estado) -> String {
    let marcas: Vec<String> = e.marcas.iter().map(|m| format!("\"{}\"", esc(m))).collect();
    format!(
        concat!(
            "{{\"event\":\"status\",\"state\":\"{}\",\"client_connected\":{},",
            "\"bytes_c2s\":{},\"bytes_s2c\":{},\"records\":{},\"marks\":[{}],",
            "\"elapsed_ms\":{},\"session_id\":\"{}\",\"capture\":\"{}\"}}"
        ),
        esc(&e.fase),
        e.cliente_conectado,
        e.bytes_c2s,
        e.bytes_s2c,
        e.registros,
        marcas.join(","),
        e.decorrido_ms,
        esc(&e.session_id),
        esc(&e.capture),
    )
}

/// Ack de encerramento: só é produzido com o arquivo já finalizado e verificado.
fn encerramento_json(r: &Resumo) -> String {
    format!(
        concat!(
            "{{\"event\":\"ok\",\"complete\":{},\"reason\":\"{}\",\"records\":{},",
            "\"bytes_c2s\":{},\"bytes_s2c\":{}}}"
        ),
        r.completo,
        esc(&r.motivo),
        r.registros,
        r.bytes_c2s,
        r.bytes_s2c,
    )
}

/// Envia `stop`/`abort` e espera o ack que o ECAP só manda depois do `END`.
fn encerrar(
    tx: &mpsc::Sender<Comando>,
    comando: impl FnOnce(mpsc::Sender<Resumo>) -> Comando,
) -> String {
    let (tx_ack, rx_ack) = mpsc::channel::<Resumo>();
    if tx.send(comando(tx_ack)).is_err() {
        return sem_ack_json();
    }
    match rx_ack.recv_timeout(ESPERA_ENCERRAMENTO) {
        Ok(resumo) => encerramento_json(&resumo),
        Err(_) => sem_ack_json(),
    }
}

/// Atende uma conexão do canal de controle: uma linha por comando.
fn atender(fluxo: TcpStream, tx: &mpsc::Sender<Comando>) {
    let mut s = fluxo;
    let _ = s.set_read_timeout(Some(ESPERA_COMANDO));
    let mut leitor = std::io::BufReader::new(match s.try_clone() {
        Ok(f) => f,
        Err(_) => return,
    });
    let mut linha = String::new();
    if leitor.read_line(&mut linha).is_err() {
        return;
    }
    let partes: Vec<&str> = linha.split_whitespace().collect();
    let resposta = match partes.as_slice() {
        ["status"] => {
            let (tx_status, rx_status) = mpsc::channel::<Estado>();
            match tx.send(Comando::Status {
                responder: tx_status,
            }) {
                Ok(()) => match rx_status.recv_timeout(ESPERA_STATUS) {
                    Ok(estado) => status_json(&estado),
                    Err(_) => encerrado_json(),
                },
                Err(_) => encerrado_json(),
            }
        }
        ["mark", nome] => {
            let _ = tx.send(Comando::Mark((*nome).to_string()));
            ok_json()
        }
        ["stop"] => encerrar(tx, |responder| Comando::Stop { responder }),
        ["abort"] => encerrar(tx, |responder| Comando::Abort { responder }),
        _ => "{\"event\":\"unknown\"}".to_string(),
    };
    let _ = writeln!(s, "{resposta}");
    // Depois de `stop`/`abort` a sessão termina e o processo sai: meio-fechar garante que o ack
    // chegue antes do encerramento, sem RST.
    if matches!(partes.as_slice(), ["stop"] | ["abort"]) {
        let _ = s.flush();
        let _ = s.shutdown(std::net::Shutdown::Write);
    }
}

fn emitir(evento: &Evento, eventos: &mut Option<std::fs::File>) {
    let linha = match evento {
        Evento::Ready {
            listen,
            session_id,
            caminho,
            control,
        } => format!(
            "{{\"event\":\"ready\",\"listen\":\"{}\",\"session_id\":\"{}\",\"capture\":\"{}\",\"control\":\"{}\",\"version\":\"{}\",\"mode\":\"capture\"}}",
            esc(listen),
            esc(session_id),
            esc(&caminho.display().to_string()),
            esc(control),
            env!("CARGO_PKG_VERSION")
        ),
        Evento::Marked { name, seq } => format!(
            "{{\"event\":\"marked\",\"name\":\"{}\",\"seq\":{}}}",
            esc(name),
            seq
        ),
        Evento::Status { estado } => format!("{{\"event\":\"status\",\"state\":\"{}\"}}", esc(estado)),
        Evento::Stopping => "{\"event\":\"stopping\"}".to_string(),
        Evento::Closed { completo, motivo } => format!(
            "{{\"event\":\"closed\",\"complete\":{},\"reason\":\"{}\"}}",
            completo,
            esc(motivo)
        ),
        Evento::Erro(m) => format!("{{\"event\":\"error\",\"message\":\"{}\"}}", esc(m)),
    };
    if let Some(arquivo) = eventos.as_mut() {
        let _ = writeln!(arquivo, "{linha}");
        let _ = arquivo.flush();
    }
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{linha}");
    let _ = out.flush();
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(raiz) = arg(&args, "--capture-root") else {
        eprintln!("E_CONFIG: --capture-root é obrigatório");
        return ExitCode::from(2);
    };
    let Some(peer) = arg(&args, "--peer") else {
        eprintln!("E_PEER: --peer é obrigatório");
        return ExitCode::from(2);
    };
    // Arquivo de eventos: sobrevive ao `start` e substitui o pipe que ninguém lê.
    let mut arquivo_eventos = match arg(&args, "--events") {
        Some(caminho) => match abrir_eventos(Path::new(&caminho)) {
            Some(f) => Some(f),
            None => {
                eprintln!("E_IO: não foi possível abrir os eventos em {caminho}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    // Canal de controle loopback: permite `mark`/`status`/`stop` de outro processo da CLI.
    let controle = match arg(&args, "--control") {
        Some(spec) => match TcpListener::bind(&spec) {
            Ok(l) => match l.local_addr() {
                Ok(a) if a.ip().is_loopback() => Some((l, a.to_string())),
                _ => {
                    eprintln!("E_BIND: controle fora de loopback: {spec}");
                    return ExitCode::from(2);
                }
            },
            Err(e) => {
                eprintln!("E_BIND: {spec}: {e}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let endereco_controle = controle
        .as_ref()
        .map(|(_, a)| a.clone())
        .unwrap_or_default();
    let cfg = Config {
        capture_root: PathBuf::from(raiz),
        peer,
        scenario: arg(&args, "--scenario").unwrap_or_else(|| "A1".into()),
        session_id: arg(&args, "--session-id").unwrap_or_else(|| "sessao".into()),
        client_path: arg(&args, "--client").unwrap_or_default(),
        client_sha256: arg(&args, "--client-sha256").unwrap_or_default(),
        client_size: arg(&args, "--client-size")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        operator: arg(&args, "--operator").unwrap_or_else(|| "operador".into()),
        control: endereco_controle,
        listen: arg(&args, "--listen").unwrap_or_else(|| "127.0.0.1:0".into()),
    };

    eprintln!("event=start ecap mode=capture peer={}", cfg.peer);
    let (tx_ctrl, rx_ctrl) = mpsc::channel::<Comando>();
    let (tx_ev, rx_ev) = mpsc::channel::<Evento>();

    // O laço de controle só para depois que o ack de encerramento foi escrito: o processo não pode
    // sair antes disso.
    let encerrado = Arc::new(AtomicBool::new(false));
    let mut controle_thread = None;
    if let Some((listener, _)) = controle {
        let tx = tx_ctrl.clone();
        let encerrado = encerrado.clone();
        controle_thread = Some(std::thread::spawn(move || {
            let _ = listener.set_nonblocking(true);
            while !encerrado.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((fluxo, _)) => atender(fluxo, &tx),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        }));
    }

    let impressor = std::thread::spawn(move || {
        for evento in rx_ev {
            emitir(&evento, &mut arquivo_eventos);
        }
    });

    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    // Comandos da CLI: uma linha por comando, sem bytes do jogo.
    let stdin = std::io::stdin();
    for linha in stdin.lock().lines().map_while(Result::ok) {
        let partes: Vec<&str> = linha.split_whitespace().collect();
        match partes.as_slice() {
            ["status"] => {
                let (tx_status, _rx_status) = mpsc::channel::<Estado>();
                let _ = tx_ctrl.send(Comando::Status {
                    responder: tx_status,
                });
            }
            ["mark", nome] => {
                let _ = tx_ctrl.send(Comando::Mark((*nome).to_string()));
            }
            ["stop"] => {
                let (tx_ack, _rx_ack) = mpsc::channel::<Resumo>();
                let _ = tx_ctrl.send(Comando::Stop { responder: tx_ack });
            }
            ["abort"] => {
                let (tx_ack, _rx_ack) = mpsc::channel::<Resumo>();
                let _ = tx_ctrl.send(Comando::Abort { responder: tx_ack });
            }
            [] => {}
            outro => eprintln!("comando desconhecido: {outro:?}"),
        }
    }

    let resultado = sessao.join();
    // Só agora o canal de controle pode morrer: o ack de `stop`/`abort` já foi escrito.
    encerrado.store(true, Ordering::Relaxed);
    if let Some(thread) = controle_thread {
        let _ = thread.join();
    }

    match resultado {
        Ok(Ok(resumo)) => {
            eprintln!(
                "event=end c2s={} s2c={} marcas={}",
                resumo.bytes_c2s,
                resumo.bytes_s2c,
                resumo.marcas.len()
            );
            let _ = impressor.join();
            ExitCode::SUCCESS
        }
        Ok(Err(erro)) => {
            eprintln!("E_IO: {erro}");
            ExitCode::FAILURE
        }
        Err(_) => ExitCode::FAILURE,
    }
}
