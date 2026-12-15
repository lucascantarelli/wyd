//! Binário `wyd-peer-a1` — peer local de captura da opção A (`endpoint-de-captura.md` §9).
//!
//! Escuta só em loopback (porta efêmera por padrão), responde ao primeiro `HEADER` do CPSock e
//! publica o endereço efetivo na primeira linha JSON. Não é `EPROD`: sem DSN, sem banco e sem rota
//! de rede. Os bytes da resposta são `H` e não podem virar golden antes da segunda leitura.

use std::io::Write;
use std::process::ExitCode;
use std::sync::mpsc;

use wyd_server::adaptador::captura::peer::{servir, Pronto, PROCEDENCIA};

fn arg(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "uso: wyd-peer-a1 [--listen 127.0.0.1:0]\n\
             peer local de captura A1: loopback, porta efêmera, resposta H ao primeiro HEADER"
        );
        return ExitCode::SUCCESS;
    }
    let listen = arg(&args, "--listen").unwrap_or_else(|| "127.0.0.1:0".into());

    let (tx, rx) = mpsc::channel::<Pronto>();
    let escuta = listen.clone();
    let sessao = std::thread::spawn(move || servir(&escuta, tx));

    match rx.recv() {
        Ok(pronto) => {
            println!(
                "{{\"event\":\"ready\",\"mode\":\"capture\",\"peer\":\"{}\",\"hypothesis\":\"{}\"}}",
                pronto.listen, PROCEDENCIA
            );
            let _ = std::io::stdout().flush();
        }
        Err(_) => {
            eprintln!("E_PEER: peer encerrou antes do bind: {listen}");
            return ExitCode::FAILURE;
        }
    }

    match sessao.join() {
        Ok(Ok(resumo)) => {
            // O `start` lê o `ready` e fecha o pipe; escrever o `closed` num stdout sem leitor
            // não pode derrubar o peer com panic — o resumo é informativo e o sucesso é o ack do ECAP.
            let mut saida = std::io::stdout();
            let _ = writeln!(
                saida,
                "{{\"event\":\"closed\",\"c2s\":{},\"s2c\":{},\"frames\":{},\"hypothesis\":\"{}\"}}",
                resumo.c2s, resumo.s2c, resumo.frames, PROCEDENCIA
            );
            let _ = saida.flush();
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            eprintln!("E_PEER: {e}");
            ExitCode::FAILURE
        }
        Err(_) => {
            eprintln!("E_PEER: thread do peer abortou");
            ExitCode::FAILURE
        }
    }
}
