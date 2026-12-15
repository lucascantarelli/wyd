//! CLI mínima dos bots: `qa`, `carga` e `convivencia` contra um alvo de processo.
//!
//! O alvo é um endpoint HTTP (`/health`, `/ready`), não o jogo. Sem handshake não há
//! login; o comando mede apenas o que o `wyd-server` já publica.

use std::process::ExitCode;
use std::time::Duration;

use wyd_bots::adaptador::ambiente::local::AmbienteLocal;
use wyd_bots::coexistence_bot;
use wyd_bots::config::{Alvo, PerfilCarga};
use wyd_bots::dominio::veredito::{carga_aprovada, convivencia_aprovada};
use wyd_bots::load_bot;
use wyd_bots::porta::ambiente::PortaDeAmbiente;
use wyd_bots::qa_bot::{self, CENARIO_PROCESSO};
use wyd_bots::reporting::RelatorioCarga;

const CENARIO_PADRAO: &str = "qa";
const ALVO_PADRAO: &str = "127.0.0.1:7100";
const CONEXOES_CONVIVENCIA: usize = 8;
const PRAZO: Duration = Duration::from_secs(1);

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let cenario = args.next().unwrap_or_else(|| String::from(CENARIO_PADRAO));
    let alvo = match ler_alvo() {
        Ok(alvo) => alvo,
        Err(erro) => {
            eprintln!("evento=erro motivo=alvo erro={erro}");
            return ExitCode::FAILURE;
        }
    };
    match cenario.as_str() {
        "qa" => cenario_qa(alvo),
        "carga" => cenario_carga(alvo),
        "convivencia" => cenario_convivencia(alvo),
        outro => cenario_desconhecido(outro),
    }
}

/// Alvo do `WYD_BOTS_ALVO`, ou o padrão do processo quando a variável falta.
fn ler_alvo() -> Result<Alvo, String> {
    let valor = std::env::var("WYD_BOTS_ALVO").unwrap_or_else(|_| String::from(ALVO_PADRAO));
    Alvo::parse(&valor)
}

/// Conexões do `WYD_BOTS_CONEXOES`; o padrão é de quem chama.
fn ler_conexoes(padrao: usize) -> usize {
    std::env::var("WYD_BOTS_CONEXOES")
        .ok()
        .and_then(|valor| valor.parse().ok())
        .unwrap_or(padrao)
}

/// `qa`: um passo por rota de processo, com relatório em texto.
fn cenario_qa(alvo: Alvo) -> ExitCode {
    let ambiente = AmbienteLocal::novo(alvo);
    let relatorio = qa_bot::executar(ambiente.alvo(), &CENARIO_PROCESSO, PRAZO);
    ambiente.escrever(&relatorio.texto());
    if relatorio.passou() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `carga`: rodada de conexões com limite opcional de p95.
fn cenario_carga(alvo: Alvo) -> ExitCode {
    let perfil = PerfilCarga {
        conexoes: ler_conexoes(PerfilCarga::referencia().conexoes),
        ..PerfilCarga::referencia()
    };
    match load_bot::executar(alvo, perfil) {
        Ok(relatorio) => {
            println!("{}", relatorio.json());
            avaliar_carga(&relatorio)
        }
        Err(erro) => {
            eprintln!("evento=erro motivo=carga erro={erro}");
            ExitCode::FAILURE
        }
    }
}

/// Reprova por p95 acima do `WYD_BOTS_P95_MS` ou por qualquer erro na amostra.
fn avaliar_carga(relatorio: &RelatorioCarga) -> ExitCode {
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
    if carga_aprovada(relatorio.erros, relatorio.p95_ms, limite) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `convivencia`: presença de clientes simultâneos contra o alvo.
fn cenario_convivencia(alvo: Alvo) -> ExitCode {
    let clientes = ler_conexoes(CONEXOES_CONVIVENCIA);
    let presenca = coexistence_bot::executar(alvo, clientes, PRAZO);
    println!(
        "{{\"saudaveis\":{},\"falhos\":{}}}",
        presenca.saudaveis, presenca.falhos
    );
    if convivencia_aprovada(presenca.falhos) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Cenário fora do contrato da CLI.
fn cenario_desconhecido(cenario: &str) -> ExitCode {
    eprintln!("evento=erro motivo=cenario desconhecido={cenario}");
    ExitCode::FAILURE
}
