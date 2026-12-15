//! Binário `wyd-capture-endpoint` — processo do ECAP (`endpoint-de-captura.md` §3).
//!
//! Escuta só em `127.0.0.1`, grava `capture.wydcap` e fala com a CLI por JSONL em stdin/stdout.
//! Não é `EPROD`: banner e `mode=capture` deixam claro que não é o servidor de jogo. Com
//! `--events <arquivo>` cada linha do fluxo de eventos também vai para o arquivo, que sobrevive ao
//! `start` da CLI.
//!
//! A fase de cada parte mora no seu módulo: `opcoes` lê e valida os argumentos, `consola` atende o
//! canal de controle e o stdin, `sessao` sobe as threads e traduz o desfecho em código de saída.
//! Aqui fica só a ordem em que elas entram.

mod consola;
mod opcoes;
mod sessao;

use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use wyd_server::adaptador::captura::ecap::{Comando, Evento};

fn main() -> ExitCode {
    executar()
}

/// Ordem do processo: argumentos, canais, threads de controle/impressão/captura, comandos do
/// stdin, encerramento do controle e desfecho.
fn executar() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut opcoes = match opcoes::ler(&args) {
        Ok(opcoes) => opcoes,
        Err(codigo) => return codigo,
    };
    eprintln!("event=start ecap mode=capture peer={}", opcoes.config.peer);
    let (tx_ctrl, rx_ctrl) = mpsc::channel::<Comando>();
    let (tx_ev, rx_ev) = mpsc::channel::<Evento>();

    // O laço de controle só para depois que o ack de encerramento foi escrito: o processo não pode
    // sair antes disso.
    let encerrado = Arc::new(AtomicBool::new(false));
    let controle =
        sessao::iniciar_controle(opcoes.controle.take(), tx_ctrl.clone(), encerrado.clone());
    let impressor = sessao::iniciar_impressao(rx_ev, opcoes.eventos.take());
    let sessao = sessao::iniciar_captura(opcoes.config, rx_ctrl, tx_ev);

    consola::ler_comandos(&tx_ctrl);

    let resultado = sessao.join();
    // Só agora o canal de controle pode morrer: o ack de `stop`/`abort` já foi escrito.
    encerrado.store(true, Ordering::Relaxed);
    if let Some(thread) = controle {
        let _ = thread.join();
    }
    sessao::desfecho(resultado, impressor)
}
