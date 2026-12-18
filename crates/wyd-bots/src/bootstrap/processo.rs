//! Processo da CLI dos bots (`qa`, `carga`, `convivencia`, `login` e `movimento`).
//!
//! A composição lê o ambiente, monta o cliente HTTP e o relógio local e entrega
//! portas à aplicação. A regra de cenário e a decisão de aprovação ficam fora
//! daqui; este módulo só escolhe o comando, publica o relatório e converte o
//! veredito em código de saída.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use crate::adaptador::ambiente::local::AmbienteLocal;
use crate::adaptador::cliente::http::ClienteHttp;
use crate::adaptador::relatorio::{json, texto};
use crate::aplicacao::executar_carga;
use crate::aplicacao::executar_cenario::executar_qa;
use crate::aplicacao::executar_convivencia;
use crate::bootstrap::{configuracao, jogo};
use crate::dominio::veredito::{carga_aprovada, convivencia_aprovada};
use crate::modelo::cenario::PerfilCarga;
use crate::modelo::passo::CENARIO_PROCESSO;
use crate::porta::ambiente::Alvo;
use crate::porta::cliente_jogo::PortaDeCliente;
use crate::porta::relogio::PortaDeRelogio;
use crate::porta::saida_relatorio::PortaDeSaidaRelatorio;
use crate::reporting::RelatorioCarga;

const CENARIO_PADRAO: &str = "qa";
const CONEXOES_CONVIVENCIA: usize = 8;
const PRAZO: Duration = Duration::from_secs(1);

/// Executa a CLI e devolve o código de saída do processo.
pub fn executar() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let cenario = args.next().unwrap_or_else(|| String::from(CENARIO_PADRAO));
    let alvo = match configuracao::alvo_do_ambiente() {
        Ok(alvo) => alvo,
        Err(erro) => {
            eprintln!("evento=erro motivo=alvo erro={erro}");
            return ExitCode::FAILURE;
        }
    };
    let ambiente = AmbienteLocal::novo(alvo);
    let (cliente, relogio) = portas(alvo);
    match cenario.as_str() {
        "qa" => cenario_qa(&ambiente, cliente, relogio),
        "carga" => cenario_carga(&ambiente, cliente, relogio),
        "convivencia" => cenario_convivencia(&ambiente, cliente),
        "login" => jogo::login(alvo),
        "movimento" => jogo::movimento(alvo, args),
        outro => cenario_desconhecido(outro),
    }
}

fn portas(alvo: Alvo) -> (Arc<dyn PortaDeCliente>, Arc<dyn PortaDeRelogio>) {
    (
        Arc::new(ClienteHttp::novo(alvo)),
        Arc::new(AmbienteLocal::novo(alvo)),
    )
}

/// `qa`: um passo por rota de processo, com relatório em texto.
fn cenario_qa(
    ambiente: &AmbienteLocal,
    cliente: Arc<dyn PortaDeCliente>,
    relogio: Arc<dyn PortaDeRelogio>,
) -> ExitCode {
    let relatorio = executar_qa(cliente.as_ref(), relogio.as_ref(), &CENARIO_PROCESSO, PRAZO);
    ambiente.escrever(&texto::formatar(&relatorio));
    if relatorio.passou() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `carga`: rodada de conexões com limite opcional de p95.
fn cenario_carga(
    ambiente: &AmbienteLocal,
    cliente: Arc<dyn PortaDeCliente>,
    relogio: Arc<dyn PortaDeRelogio>,
) -> ExitCode {
    let perfil = PerfilCarga {
        conexoes: configuracao::conexoes_do_ambiente(PerfilCarga::referencia().conexoes),
        ..PerfilCarga::referencia()
    };
    match executar_carga::executar(cliente, relogio, perfil) {
        Ok(relatorio) => {
            ambiente.escrever(&json::formatar(&relatorio));
            avaliar_carga(&relatorio)
        }
        Err(erro) => {
            eprintln!("evento=erro motivo=carga erro={erro}");
            ExitCode::FAILURE
        }
    }
}

/// Reprova por p95 acima de `WYD_BOTS_P95_MS` ou por qualquer erro na amostra.
fn avaliar_carga(relatorio: &RelatorioCarga) -> ExitCode {
    let limite = configuracao::limite_p95_do_ambiente();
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
fn cenario_convivencia(ambiente: &AmbienteLocal, cliente: Arc<dyn PortaDeCliente>) -> ExitCode {
    let clientes = configuracao::conexoes_do_ambiente(CONEXOES_CONVIVENCIA);
    let presenca = executar_convivencia::executar(cliente, clientes, PRAZO);
    ambiente.escrever(&format!(
        "{{\"saudaveis\":{},\"falhos\":{}}}",
        presenca.saudaveis, presenca.falhos
    ));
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
