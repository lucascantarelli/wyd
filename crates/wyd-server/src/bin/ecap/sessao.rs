//! Threads da sessão ECAP — controle, impressão de eventos e captura — e o desfecho do processo.

use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use wyd_server::adaptador::captura::ecap::{capturar, Comando, Config, Erro, Evento, Resumo};

/// Liga o laço do canal de controle; `None` quando o processo subiu sem `--control`.
pub(super) fn iniciar_controle(
    controle: Option<(TcpListener, String)>,
    tx: mpsc::Sender<Comando>,
    encerrado: Arc<AtomicBool>,
) -> Option<std::thread::JoinHandle<()>> {
    let (listener, _) = controle?;
    Some(std::thread::spawn(move || {
        let _ = listener.set_nonblocking(true);
        let mut ativos = Vec::new();
        while !encerrado.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((fluxo, _)) => {
                    let tx = tx.clone();
                    ativos.push(std::thread::spawn(move || {
                        super::consola::atender(fluxo, &tx);
                    }));
                    ativos.retain(|h: &std::thread::JoinHandle<()>| !h.is_finished());
                }
                Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
        // O ack de `stop`/`abort` só pode sair depois que o atendimento terminar de escrevê-lo.
        for ativo in ativos {
            let _ = ativo.join();
        }
    }))
}

/// Uma linha de evento por vez, no stdout e no arquivo quando ele existe.
pub(super) fn iniciar_impressao(
    rx: mpsc::Receiver<Evento>,
    eventos: Option<std::fs::File>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut eventos = eventos;
        for evento in rx {
            super::consola::emitir(&evento, &mut eventos);
        }
    })
}

/// A sessão de captura roda na thread própria e devolve o resumo (ou o erro) pelo join.
pub(super) fn iniciar_captura(
    config: Config,
    rx_ctrl: mpsc::Receiver<Comando>,
    tx_ev: mpsc::Sender<Evento>,
) -> std::thread::JoinHandle<Result<Resumo, Erro>> {
    std::thread::spawn(move || capturar(config, rx_ctrl, tx_ev))
}

/// Encerra o processo com o desfecho da sessão: resumo em `event=end`, erro em `E_IO`.
pub(super) fn desfecho(
    resultado: std::thread::Result<Result<Resumo, Erro>>,
    impressor: std::thread::JoinHandle<()>,
) -> std::process::ExitCode {
    match resultado {
        Ok(Ok(resumo)) => {
            eprintln!(
                "event=end c2s={} s2c={} marcas={}",
                resumo.bytes_c2s,
                resumo.bytes_s2c,
                resumo.marcas.len()
            );
            let _ = impressor.join();
            std::process::ExitCode::SUCCESS
        }
        Ok(Err(erro)) => {
            eprintln!("E_IO: {erro}");
            std::process::ExitCode::FAILURE
        }
        Err(_) => std::process::ExitCode::FAILURE,
    }
}
