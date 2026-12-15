//! Argumentos de linha de comando do ECAP e o que eles abrem antes da sessão começar.
//!
//! Cada argumento obrigatório que falta ou não abre devolve o código de configuração `2`, com a
//! mensagem `E_CONFIG`/`E_PEER`/`E_IO`/`E_BIND` que a CLI reconhece.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use wyd_server::adaptador::captura::ecap::Config;

/// Código de saída para linha de comando inválida (o mesmo de antes da divisão).
const CODIGO_DE_CONFIG: u8 = 2;

/// Tudo o que o processo precisa antes de subir as threads: configuração da sessão, arquivo de
/// eventos já aberto e o listener de controle validado como loopback.
pub(super) struct Opcoes {
    /// Configuração da sessão de captura.
    pub(super) config: Config,
    /// Arquivo de eventos (`--events`), quando pedido.
    pub(super) eventos: Option<std::fs::File>,
    /// Listener de controle (`--control`) com o endereço efetivo, quando pedido.
    pub(super) controle: Option<(TcpListener, String)>,
}

/// Lê os argumentos na ordem do contrato: obrigatórios, arquivo de eventos, controle e configuração.
pub(super) fn ler(args: &[String]) -> Result<Opcoes, ExitCode> {
    let raiz = obrigatorio(
        args,
        "--capture-root",
        "E_CONFIG: --capture-root é obrigatório",
    )?;
    let peer = obrigatorio(args, "--peer", "E_PEER: --peer é obrigatório")?;
    let eventos = arquivo_de_eventos(args)?;
    let controle = canal_de_controle(args)?;
    let endereco_controle = controle
        .as_ref()
        .map(|(_, endereco)| endereco.clone())
        .unwrap_or_default();
    Ok(Opcoes {
        config: configuracao(args, raiz, peer, endereco_controle),
        eventos,
        controle,
    })
}

/// Valor de `--flag <valor>`; sem a flag, `None`.
pub(super) fn arg(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Argumento sem o qual o processo não começa: a ausência vira a mensagem e o código `2`.
fn obrigatorio(args: &[String], nome: &str, mensagem: &str) -> Result<String, ExitCode> {
    arg(args, nome).ok_or_else(|| {
        eprintln!("{mensagem}");
        ExitCode::from(CODIGO_DE_CONFIG)
    })
}

/// Configuração da sessão, com os padrões de `endpoint-de-captura.md`.
fn configuracao(args: &[String], raiz: String, peer: String, controle: String) -> Config {
    Config {
        capture_root: PathBuf::from(raiz),
        peer,
        scenario: arg(args, "--scenario").unwrap_or_else(|| "A1".into()),
        session_id: arg(args, "--session-id").unwrap_or_else(|| "sessao".into()),
        client_path: arg(args, "--client").unwrap_or_default(),
        client_sha256: arg(args, "--client-sha256").unwrap_or_default(),
        client_size: arg(args, "--client-size")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        operator: arg(args, "--operator").unwrap_or_else(|| "operador".into()),
        control: controle,
        listen: arg(args, "--listen").unwrap_or_else(|| "127.0.0.1:0".into()),
    }
}

/// Arquivo de eventos: sobrevive ao `start` e substitui o pipe que ninguém lê.
fn arquivo_de_eventos(args: &[String]) -> Result<Option<std::fs::File>, ExitCode> {
    let Some(caminho) = arg(args, "--events") else {
        return Ok(None);
    };
    match abrir_eventos(Path::new(&caminho)) {
        Some(arquivo) => Ok(Some(arquivo)),
        None => {
            eprintln!("E_IO: não foi possível abrir os eventos em {caminho}");
            Err(ExitCode::from(CODIGO_DE_CONFIG))
        }
    }
}

/// Abre o arquivo de eventos em modo append, criando a pasta da sessão.
fn abrir_eventos(caminho: &Path) -> Option<std::fs::File> {
    if let Some(pai) = caminho.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .ok()
}

/// Canal de controle loopback: permite `mark`/`status`/`stop` de outro processo da CLI.
fn canal_de_controle(args: &[String]) -> Result<Option<(TcpListener, String)>, ExitCode> {
    let Some(spec) = arg(args, "--control") else {
        return Ok(None);
    };
    let listener = match TcpListener::bind(&spec) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!("E_BIND: {spec}: {erro}");
            return Err(ExitCode::from(CODIGO_DE_CONFIG));
        }
    };
    match listener.local_addr() {
        Ok(endereco) if endereco.ip().is_loopback() => Ok(Some((listener, endereco.to_string()))),
        _ => {
            eprintln!("E_BIND: controle fora de loopback: {spec}");
            Err(ExitCode::from(CODIGO_DE_CONFIG))
        }
    }
}
