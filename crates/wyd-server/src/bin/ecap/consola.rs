//! Canal de controle do ECAP, fluxo de eventos em JSONL e comandos vindos do stdin.

use std::io::{BufRead, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::time::Duration;

use wyd_server::adaptador::captura::ecap::{Comando, Estado, Evento, Resumo};

/// Teto de bytes lidos de uma linha do canal de controle.
const MAX_LINHA_CONTROLE: usize = 4 * 1024;
/// Espera máxima pela resposta de `status` no canal de controle.
const ESPERA_STATUS: Duration = Duration::from_secs(2);
/// Espera máxima pelo ack de `stop`/`abort`, que só chega depois do `END`.
const ESPERA_ENCERRAMENTO: Duration = Duration::from_secs(10);
/// Espera máxima por uma linha de comando de um cliente do canal de controle.
const ESPERA_COMANDO: Duration = Duration::from_secs(5);

/// Escapa aspas e barras para o valor caber numa linha JSON.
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

/// Uma linha JSONL por evento, no stdout e no arquivo quando ele existe.
pub(super) fn emitir(evento: &Evento, eventos: &mut Option<std::fs::File>) {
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

/// Comandos da CLI: uma linha por comando, sem bytes do jogo.
pub(super) fn ler_comandos(tx: &mpsc::Sender<Comando>) {
    let stdin = std::io::stdin();
    for linha in stdin.lock().lines().map_while(Result::ok) {
        let partes: Vec<&str> = linha.split_whitespace().collect();
        match partes.as_slice() {
            ["status"] => {
                let (tx_status, _rx_status) = mpsc::channel::<Estado>();
                let _ = tx.send(Comando::Status {
                    responder: tx_status,
                });
            }
            ["mark", nome] => {
                let _ = tx.send(Comando::Mark((*nome).to_string()));
            }
            ["stop"] => {
                let (tx_ack, _rx_ack) = mpsc::channel::<Resumo>();
                let _ = tx.send(Comando::Stop { responder: tx_ack });
            }
            ["abort"] => {
                let (tx_ack, _rx_ack) = mpsc::channel::<Resumo>();
                let _ = tx.send(Comando::Abort { responder: tx_ack });
            }
            [] => {}
            outro => eprintln!("comando desconhecido: {outro:?}"),
        }
    }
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
pub(super) fn atender(fluxo: TcpStream, tx: &mpsc::Sender<Comando>) {
    let mut s = fluxo;
    let _ = s.set_read_timeout(Some(ESPERA_COMANDO));
    let _ = s.set_write_timeout(Some(ESPERA_COMANDO));
    let mut leitor = std::io::BufReader::new(match s.try_clone() {
        Ok(f) => f,
        Err(_) => return,
    });
    let mut linha = String::new();
    let lido = (&mut leitor)
        .take(MAX_LINHA_CONTROLE as u64 + 1)
        .read_line(&mut linha);
    if lido.is_err() {
        return;
    }
    if linha.len() > MAX_LINHA_CONTROLE {
        let _ = writeln!(s, "{{\"event\":\"unknown\"}}");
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
