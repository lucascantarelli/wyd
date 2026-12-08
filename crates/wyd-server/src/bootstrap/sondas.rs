//! Entradas do processo: identidade do canal, endereço das sondas e saídas de linha de comando.

use std::env;
use std::process::ExitCode;

use wyd_server::channel::Canal;
use wyd_server::health;

/// Bind do login CPSock e arquivo de contas, cada um com o seu padrão de desenvolvimento.
pub(super) struct Login {
    /// Bind TCP do CPSock (`WYD_SERVER_CPSOCK_BIND`).
    pub(super) bind: String,
    /// Arquivo `login:hash-argon2id` (`WYD_SERVER_ACCOUNTS`).
    pub(super) contas: String,
}

/// Canal da instância, lido de `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL`.
pub(super) fn canal_do_ambiente() -> Result<Canal, ExitCode> {
    Canal::do_ambiente().map_err(|erro| {
        eprintln!("event=fatal motivo=canal_invalido erro={erro}");
        ExitCode::FAILURE
    })
}

/// Bind das sondas: `WYD_SERVER_HEALTH_BIND` ou o padrão do canal.
pub(super) fn endereco_de_saude(canal: &Canal) -> String {
    env::var("WYD_SERVER_HEALTH_BIND").unwrap_or_else(|_| canal.bind_padrao())
}

/// `--health` é a sonda do `HEALTHCHECK` do container: consulta o próprio processo e encerra com
/// 0/1, sem depender de `curl` na imagem.
pub(super) fn sonda_pedida() -> bool {
    env::args().any(|argumento| argumento == "--health")
}

/// Consulta a sonda no endereço já resolvido; qualquer resposta que não seja `true` reprova.
///
/// Quando o bind é `0.0.0.0`, a conexão de destino usa `127.0.0.1` — `alvo_sonda` cuida disso.
pub(super) fn sondar_saude(endereco: &str) -> Result<(), ExitCode> {
    match health::sondar(&health::alvo_sonda(endereco)) {
        Ok(true) => Ok(()),
        _ => Err(ExitCode::FAILURE),
    }
}

/// `--hash-senha <senha>` imprime o hash para o arquivo de contas e encerra.
pub(super) fn imprimir_hash(senha: &str) -> Result<(), ExitCode> {
    match wyd_server::login::contas::hash_de_senha(senha) {
        Ok(hash) => {
            println!("{hash}");
            Ok(())
        }
        Err(erro) => {
            eprintln!("event=fatal motivo=hash erro={erro}");
            Err(ExitCode::FAILURE)
        }
    }
}

/// Bind do login CPSock e arquivo de contas; o login autentica contra este arquivo.
pub(super) fn login_do_ambiente() -> Login {
    Login {
        bind: env::var("WYD_SERVER_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281")),
        contas: env::var("WYD_SERVER_ACCOUNTS")
            .unwrap_or_else(|_| String::from("crates/wyd-server/contas.dev")),
    }
}

/// Bind das métricas Prometheus.
pub(super) fn metricas_do_ambiente() -> String {
    env::var("WYD_SERVER_METRICS_BIND").unwrap_or_else(|_| String::from("127.0.0.1:9898"))
}

/// Bind do canal de jogo (TCP do cliente).
pub(super) fn game_do_ambiente() -> String {
    env::var("WYD_SERVER_GAME_BIND").unwrap_or_else(|_| String::from("127.0.0.1:7200"))
}

/// Valor de `--flag <valor>` nos argumentos do processo.
pub(super) fn argumento(flag: &str) -> Option<String> {
    let mut args = env::args().skip(1);
    while let Some(argumento) = args.next() {
        if argumento == flag {
            return args.next();
        }
    }
    None
}
