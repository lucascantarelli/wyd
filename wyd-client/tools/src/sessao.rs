//! Argumentos, estado da sessão e JSON mínimo da CLI `wyd-captura`.

use std::path::{Path, PathBuf};

use wyd_server::adaptador::captura::ecap::sha256_hex;

use crate::adapters;

pub(crate) fn flag(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

pub(crate) fn posicional(args: &[String]) -> Option<String> {
    args.get(1).filter(|a| !a.starts_with('-')).cloned()
}

pub(crate) fn dois_canais_pedido(args: &[String]) -> bool {
    args.iter().any(|a| a == "--dois-canais")
}

pub(crate) fn dir_sessao(args: &[String]) -> Result<PathBuf, String> {
    if let Some(d) = flag(args, "--session-dir") {
        return Ok(PathBuf::from(d));
    }
    let raiz = flag(args, "--capture-root").ok_or("--capture-root ou --session-dir")?;
    let sessao = flag(args, "--session-id").unwrap_or_else(|| "sessao".into());
    Ok(Path::new(&raiz).join(sessao))
}

pub(crate) fn mesmo_caminho(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

/// Devolve o ID da outra sessão aberta que já registra o mesmo `client_dir`.
pub(crate) fn client_dir_em_outra_sessao(
    raiz: &Path,
    sessao: &str,
    client_dir: &Path,
) -> Option<String> {
    let entradas = std::fs::read_dir(raiz).ok()?;
    for entrada in entradas.flatten() {
        let dir = entrada.path();
        if dir.file_name().and_then(|n| n.to_str()) == Some(sessao) {
            continue;
        }
        let pares = estado(&dir.join("cli-state.json"));
        let Some(cliente_dir) = campo(&pares, "client_dir")
            .map(|s| json_unesc(&s))
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        if dir.join("ficha.md").exists() {
            continue;
        }
        if mesmo_caminho(Path::new(&cliente_dir), client_dir) {
            let outro = campo(&pares, "session_id")
                .unwrap_or_else(|| entrada.file_name().to_string_lossy().into_owned());
            return Some(outro);
        }
    }
    None
}

pub(crate) fn estado(caminho: &Path) -> Vec<(String, String)> {
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        return Vec::new();
    };
    estado_de_linha(&texto)
}

pub(crate) fn estado_de_linha(linha: &str) -> Vec<(String, String)> {
    let mut pares = Vec::new();
    let mut resto = linha;
    while let Some(inicio) = resto.find('"') {
        let depois = &resto[inicio + 1..];
        let Some(fim) = depois.find('"') else { break };
        let chave = &depois[..fim];
        let apos = &depois[fim + 1..];
        if let Some(v) = apos.strip_prefix(':') {
            if let Some(v) = v.strip_prefix('"') {
                if let Some(f) = v.find('"') {
                    pares.push((chave.to_string(), v[..f].to_string()));
                    resto = &v[f + 1..];
                    continue;
                }
            } else {
                let fimv = v.find([',', '}']).unwrap_or(v.len());
                pares.push((chave.to_string(), v[..fimv].trim().to_string()));
                resto = &v[fimv..];
                continue;
            }
        }
        resto = &depois[fim + 1..];
    }
    pares
}

/// Desfaz o escape de uma string JSON lida por `estado_de_linha` (caminhos do Windows).
pub(crate) fn json_unesc(s: &str) -> String {
    s.replace("\\\\", "\\").replace("\\\"", "\"")
}

pub(crate) fn campo(pares: &[(String, String)], chave: &str) -> Option<String> {
    pares
        .iter()
        .find(|(k, _)| k == chave)
        .map(|(_, v)| v.clone())
}

pub(crate) struct EstadoDaSessao<'a> {
    pub(crate) pid: u32,
    pub(crate) listen: &'a str,
    pub(crate) controle: &'a str,
    pub(crate) captura: &'a str,
    pub(crate) eventos: &'a str,
    pub(crate) sessao: &'a str,
    pub(crate) cliente: &'a str,
    pub(crate) sha_antes: &'a str,
    pub(crate) tamanho: u64,
    pub(crate) peer: &'a str,
    pub(crate) peer_pid: u32,
    pub(crate) peer_spawned: bool,
    pub(crate) operador: &'a str,
    pub(crate) cenario: &'a str,
    pub(crate) inicio_utc: &'a str,
    pub(crate) adaptador: &'a str,
    pub(crate) preparo: Option<&'a adapters::Preparo>,
}

pub(crate) fn estado_da_sessao(e: &EstadoDaSessao<'_>) -> String {
    let texto = |f: fn(&adapters::Preparo) -> String| e.preparo.map(f).unwrap_or_default();
    format!(
        concat!(
            "{{\"pid\":{},\"listen\":\"{}\",\"control\":\"{}\",\"capture\":\"{}\",",
            "\"events\":\"{}\",\"session_id\":\"{}\",\"client\":\"{}\",",
            "\"client_sha256\":\"{}\",\"client_size\":{},\"peer\":\"{}\",",
            "\"peer_pid\":{},\"peer_spawned\":{},",
            "\"operator\":\"{}\",\"scenario\":\"{}\",\"started_at_utc\":\"{}\",",
            "\"adapter\":\"{}\",",
            "\"client_dir\":\"{}\",\"backup\":\"{}\",",
            "\"serverlist_sha256_antes\":\"{}\",\"serverlist_sha256_depois\":\"{}\",",
            "\"sn_sha256_antes\":\"{}\",\"sn_sha256_depois\":\"{}\"}}"
        ),
        e.pid,
        json_str(e.listen),
        json_str(e.controle),
        json_str(e.captura),
        json_str(e.eventos),
        json_str(e.sessao),
        json_str(e.cliente),
        json_str(e.sha_antes),
        e.tamanho,
        json_str(e.peer),
        e.peer_pid,
        e.peer_spawned,
        json_str(e.operador),
        json_str(e.cenario),
        json_str(e.inicio_utc),
        json_str(e.adaptador),
        texto(|p| p.client_dir.display().to_string()),
        texto(|p| p.backup_dir.display().to_string()),
        texto(|p| p.serverlist_sha256_antes.clone()),
        texto(|p| p.serverlist_sha256_depois.clone()),
        texto(|p| p.sn_sha256_antes.clone()),
        texto(|p| p.sn_sha256_depois.clone())
    )
}

/// Escapa uma string para JSON (caminhos do Windows e aspas).
pub(crate) fn json_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `SHA-256` de um arquivo em hexadecimal minúsculo.
pub(crate) fn sha256_arquivo(caminho: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(caminho)?;
    Ok(sha256_hex(&bytes))
}

/// `SHA-256` e tamanho do cliente, medidos no arquivo.
pub(crate) fn hash_cliente(caminho: &Path) -> Result<(String, u64), String> {
    let tamanho = std::fs::metadata(caminho)
        .map_err(|e| format!("{}: {e}", caminho.display()))?
        .len();
    let sha = sha256_arquivo(caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    Ok((sha, tamanho))
}
