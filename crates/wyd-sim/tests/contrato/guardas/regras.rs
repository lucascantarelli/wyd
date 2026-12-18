//! Regras puras da guarda `S5`: IO proibido em `src/` e teto de 300 linhas.

use std::fs;
use std::path::{Path, PathBuf};

pub(super) const TETO_DE_LINHAS: usize = 300;

const TERMOS_PROIBIDOS: [&str; 22] = [
    "std::fs",
    "std::io",
    "std::net",
    "std::process",
    "std::env",
    "std::time",
    "reqwest",
    "sqlx",
    "tokio",
    "axum",
    "hyper",
    "diesel",
    "postgres",
    "rusqlite",
    "sea_orm",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "File::",
    "OpenOptions",
    "Command::new",
    "println!",
];

pub(super) struct ArquivoFonte {
    pub(super) caminho: String,
    pub(super) conteudo: String,
}

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) -> Result<(), String> {
    let entradas = fs::read_dir(dir).map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
    for entrada in entradas {
        let entrada = entrada.map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida)?;
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
    Ok(())
}

pub(super) fn carregar_arvore(
    raiz: &Path,
    diretorios: &[&str],
) -> Result<Vec<ArquivoFonte>, String> {
    let mut fontes = Vec::new();
    for diretorio in diretorios {
        let base = raiz.join(diretorio);
        let mut caminhos = Vec::new();
        arquivos_rs(&base, &mut caminhos)?;
        caminhos.sort();
        for caminho in caminhos {
            let relativo = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            let conteudo =
                fs::read_to_string(&caminho).map_err(|erro| format!("lê {relativo}: {erro}"))?;
            fontes.push(ArquivoFonte {
                caminho: relativo,
                conteudo,
            });
        }
    }
    fontes.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    if fontes.is_empty() {
        return Err(format!("nenhum .rs em {diretorios:?}"));
    }
    Ok(fontes)
}

fn sem_comentario(linha: &str) -> &str {
    linha.split("//").next().unwrap_or(linha)
}

fn producao(texto: &str) -> &str {
    let mut inicio = 0;
    for linha in texto.split_inclusive('\n') {
        if sem_comentario(linha)
            .trim_start()
            .starts_with("#[cfg(test)]")
        {
            return &texto[..inicio];
        }
        inicio += linha.len();
    }
    texto
}

pub(super) fn violacoes_de_io(fontes: &[ArquivoFonte]) -> Vec<String> {
    let mut violacoes = Vec::new();
    for fonte in fontes {
        let codigo = producao(&fonte.conteudo);
        for (indice, linha) in codigo.lines().enumerate() {
            let linha = sem_comentario(linha);
            for termo in TERMOS_PROIBIDOS {
                if linha.contains(termo) {
                    violacoes.push(format!(
                        "{}:{} usa termo proibido `{termo}`",
                        fonte.caminho,
                        indice + 1
                    ));
                }
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    violacoes
}

pub(super) fn violacoes_de_dependencias(manifesto: &str) -> Vec<String> {
    let mut secao = String::new();
    let mut violacoes = Vec::new();
    for (indice, linha) in manifesto.lines().enumerate() {
        let codigo = linha.split('#').next().unwrap_or(linha).trim();
        if codigo.is_empty() {
            continue;
        }
        if codigo.starts_with('[') && codigo.ends_with(']') {
            secao = codigo.trim_matches(&['[', ']'][..]).to_string();
            continue;
        }
        let producao = secao == "dependencies"
            || secao.starts_with("dependencies.")
            || secao == "build-dependencies"
            || secao.ends_with(".dependencies");
        if producao && codigo.contains('=') {
            let nome = codigo.split('=').next().unwrap_or("").trim();
            violacoes.push(format!(
                "Cargo.toml:{} declara dependência de produção `{nome}`",
                indice + 1
            ));
        }
    }
    violacoes
}

pub(super) fn violacoes_de_teto(fontes: &[ArquivoFonte], limite: usize) -> Vec<String> {
    let mut acima: Vec<String> = fontes
        .iter()
        .filter_map(|fonte| {
            let linhas = fonte.conteudo.lines().count();
            (linhas > limite).then(|| format!("{} ({linhas} linhas)", fonte.caminho))
        })
        .collect();
    acima.sort();
    acima.dedup();
    acima
}

pub(super) fn raiz_do_crate() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub(super) fn fonte(caminho: &str, conteudo: String) -> ArquivoFonte {
    ArquivoFonte {
        caminho: caminho.to_string(),
        conteudo,
    }
}
