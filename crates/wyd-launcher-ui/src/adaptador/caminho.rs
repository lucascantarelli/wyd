//! Caminhos da pasta do jogo, do executável e do log local da janela.

use std::path::{Path, PathBuf};

use wyd_launcher::api::EXE_PADRAO;

/// Anexa uma linha ao `WYDLauncher.log` da pasta (nunca falha para o chamador).
pub fn registrar_log(dir: &Path, mensagem: &str) {
    use std::io::Write;
    let caminho = dir.join("WYDLauncher.log");
    if let Ok(mut arquivo) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&caminho)
    {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(arquivo, "[{}] {}", ts, mensagem);
    }
}

/// Valor do argumento `nome` quando ele vem seguido de algo que não é outra flag.
#[must_use]
pub fn arg_valor(args: &[String], nome: &str) -> Option<String> {
    let posicao = args.iter().position(|a| a == nome)?;
    args.get(posicao + 1)
        .filter(|valor| !valor.starts_with("--"))
        .cloned()
}

/// Pasta do jogo quando nenhuma foi pedida: a pasta deste executável.
#[must_use]
pub fn pasta_padrao() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Resolve a pasta do jogo a partir de `--dir`, do ambiente ou do executável.
#[must_use]
pub fn resolver_pasta(args: &[String]) -> PathBuf {
    arg_valor(args, "--dir")
        .or_else(|| std::env::var("WYD_LAUNCHER_DIR").ok())
        .filter(|valor| !valor.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(pasta_padrao)
}

/// Resolve o nome do executável a partir de `--exe`, do ambiente ou do padrão do cliente.
#[must_use]
pub fn resolver_exe(args: &[String]) -> String {
    arg_valor(args, "--exe")
        .or_else(|| std::env::var("WYD_LAUNCHER_EXE").ok())
        .filter(|valor| !valor.is_empty())
        .unwrap_or_else(|| EXE_PADRAO.to_string())
}
