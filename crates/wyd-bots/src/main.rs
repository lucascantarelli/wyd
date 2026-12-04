//! CLI mínima dos bots: `qa`, `carga` e `convivencia` contra um alvo de processo.
//!
//! O alvo é um endpoint HTTP (`/health`, `/ready`), não o jogo. Sem handshake não há
//! login; o comando mede apenas o que o `wyd-server` já publica.

use std::process::ExitCode;
use std::time::Duration;

use wyd_bots::coexistence_bot;
use wyd_bots::config::{Alvo, PerfilCarga};
use wyd_bots::load_bot;
use wyd_bots::qa_bot::{self, CENARIO_PROCESSO};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let cenario = args.next().unwrap_or_else(|| String::from("qa"));
    let alvo = match Alvo::parse(
        &std::env::var("WYD_BOTS_ALVO").unwrap_or_else(|_| String::from("127.0.0.1:7100")),
    ) {
        Ok(alvo) => alvo,
        Err(erro) => {
            eprintln!("evento=erro motivo=alvo erro={erro}");
            return ExitCode::FAILURE;
        }
    };
    match cenario.as_str() {
        "qa" => {
            let relatorio = qa_bot::executar(alvo, &CENARIO_PROCESSO, Duration::from_secs(1));
            println!("{}", relatorio.texto());
            if relatorio.passou() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "carga" => {
            let conexoes = std::env::var("WYD_BOTS_CONEXOES")
                .ok()
                .and_then(|valor| valor.parse().ok())
                .unwrap_or(PerfilCarga::referencia().conexoes);
            let perfil = PerfilCarga {
                conexoes,
                ..PerfilCarga::referencia()
            };
            match load_bot::executar(alvo, perfil) {
                Ok(relatorio) => {
                    println!("{}", relatorio.json());
                    let limite = std::env::var("WYD_BOTS_P95_MS")
                        .ok()
                        .and_then(|valor| valor.parse::<u64>().ok());
                    if let Some(limite) = limite {
                        if relatorio.p95_ms > limite {
                            eprintln!(
                                "evento=reprovado motivo=p95 p95_ms={} limite_ms={limite}",
                                relatorio.p95_ms
                            );
                            return ExitCode::FAILURE;
                        }
                    }
                    if relatorio.erros == 0 {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(erro) => {
                    eprintln!("evento=erro motivo=carga erro={erro}");
                    ExitCode::FAILURE
                }
            }
        }
        "convivencia" => {
            let clientes = std::env::var("WYD_BOTS_CONEXOES")
                .ok()
                .and_then(|valor| valor.parse().ok())
                .unwrap_or(8);
            let presenca = coexistence_bot::executar(alvo, clientes, Duration::from_secs(1));
            println!(
                "{{\"saudaveis\":{},\"falhos\":{}}}",
                presenca.saudaveis, presenca.falhos
            );
            if presenca.falhos == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        outro => {
            eprintln!("evento=erro motivo=cenario desconhecido={outro}");
            ExitCode::FAILURE
        }
    }
}
