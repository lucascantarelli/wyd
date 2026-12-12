//! Processo: sonda de container, composição e escuta.

use super::composicao::montar;
use super::configuracao::do_ambiente;
use crate::adaptadores::entrada::http::servidor::servir_com_banco_e_controle;
use crate::adaptadores::entrada::http::sondar;
use std::env;
use std::process::ExitCode;

/// Sobe o processo: `--health`, configuração, grafo e escuta.
pub async fn subir() -> ExitCode {
    let endereco = env::var("WYD_GATEWAY_BIND")
        .unwrap_or_else(|_| String::from(super::configuracao::BIND_PADRAO));
    // `--health` é a sonda do `HEALTHCHECK` do container: consulta o próprio processo
    // e encerra com 0/1, sem depender de `curl` na imagem.
    if env::args().any(|argumento| argumento == "--health") {
        return match sondar(&endereco) {
            Ok(true) => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        };
    }

    let config = match do_ambiente() {
        Ok(config) => config,
        Err(erro) => return fatal(&erro),
    };
    let grafo = match montar(&config).await {
        Ok(grafo) => grafo,
        Err(erro) => return fatal(&erro),
    };

    println!("event=start modo=banco bind={}", config.endereco);
    if let Err(erro) =
        servir_com_banco_e_controle(&config.endereco, grafo.banco, grafo.auth, grafo.controle).await
    {
        eprintln!(
            "event=fatal motivo=bind endereco={} erro={erro}",
            config.endereco
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn fatal(erro: &dyn std::fmt::Display) -> ExitCode {
    eprintln!("event=fatal motivo={erro}");
    ExitCode::FAILURE
}
