//! Composition root do `wyd-admin`.
//!
//! Lê `WYD_DB_URL_ADMIN`, abre o pool como `wyd_admin`, carrega o mapa de
//! controle do `wyd-server` e sobe as sondas e as rotas do contrato. Endereço
//! por `WYD_GATEWAY_BIND` (padrão de desenvolvimento `127.0.0.1:7600`). Sem DSN o
//! processo recusa subir e nomeia a variável; `WYD_SERVER_CONTROL_URLS`
//! malformada também é fatal.

use std::env;
use std::process::ExitCode;
use wyd_admin::banco::Banco;
use wyd_admin::http::{config_padrao, servir_com_banco_e_controle, sondar};
use wyd_admin::server::{ClienteControle, ConfigControle};

#[tokio::main]
async fn main() -> ExitCode {
    let endereco = env::var("WYD_GATEWAY_BIND").unwrap_or_else(|_| String::from("127.0.0.1:7600"));
    // `--health` é a sonda do `HEALTHCHECK` do container: consulta o próprio processo
    // e encerra com 0/1, sem depender de `curl` na imagem.
    if env::args().any(|argumento| argumento == "--health") {
        return match sondar(&endereco) {
            Ok(true) => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        };
    }

    let dsn = match env::var("WYD_DB_URL_ADMIN") {
        Ok(dsn) if !dsn.trim().is_empty() => dsn,
        _ => {
            eprintln!("event=fatal motivo=dsn_ausente variavel=WYD_DB_URL_ADMIN");
            return ExitCode::FAILURE;
        }
    };
    let banco = match Banco::conectar(&dsn).await {
        Ok(banco) => banco,
        Err(erro) => {
            eprintln!("event=fatal motivo=banco erro={erro}");
            return ExitCode::FAILURE;
        }
    };

    let controle = match ConfigControle::do_ambiente().and_then(ClienteControle::novo) {
        Ok(controle) => controle,
        Err(erro) => {
            eprintln!("event=fatal motivo=controle erro={erro}");
            return ExitCode::FAILURE;
        }
    };

    println!("event=start modo=banco bind={endereco}");
    if let Err(erro) =
        servir_com_banco_e_controle(&endereco, banco, config_padrao(), controle).await
    {
        eprintln!("event=fatal motivo=bind endereco={endereco} erro={erro}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
