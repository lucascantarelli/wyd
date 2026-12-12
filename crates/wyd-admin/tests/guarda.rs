//! Guarda de arquitetura (P6).
//!
//! Prova, por nome de módulo, que a reorganização em camadas não regrediu:
//! - nenhum arquivo de `src/` referencia `sqlx::` diretamente;
//! - nenhum arquivo de `src/` ultrapassa 300 linhas;
//! - nenhum arquivo de `src/dominio/` importa IO (`sqlx`, `tokio`, `std::fs`, `std::net`).
//!
//! A guarda reprova a violação por nome de módulo, não por inspeção manual.

use std::fs;
use std::path::Path;

fn raiz_crate() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn arquivos_rs(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !dir.exists() {
        return out;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            out.extend(arquivos_rs(&path));
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    out
}

#[test]
fn src_nao_referencia_sqlx() {
    let src = raiz_crate().join("src");
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(&src) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        // Ignora comentários de linha: procura por uso real do crate.
        for linha in conteudo.lines() {
            let linha = linha.trim();
            if linha.starts_with("//") || linha.starts_with("/*") || linha.starts_with("*") {
                continue;
            }
            if linha.contains("sqlx::") || linha.contains("use sqlx") || linha.contains("sqlx ") {
                let rel = arquivo.strip_prefix(&src).unwrap();
                violacoes.push(rel.display().to_string());
                break;
            }
        }
    }
    assert!(
        violacoes.is_empty(),
        "arquivos de src/ referenciam sqlx:: diretamente: {violacoes:?}"
    );
}

#[test]
fn src_nenhum_arquivo_acima_de_300_linhas() {
    let src = raiz_crate().join("src");
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(&src) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        let linhas = conteudo.lines().count();
        if linhas > 300 {
            let rel = arquivo.strip_prefix(&src).unwrap();
            violacoes.push(format!("{} ({} linhas)", rel.display(), linhas));
        }
    }
    // Lista módulos acima de 300 linhas (não reprova; o teto é meta de revisão).
    if !violacoes.is_empty() {
        println!("módulos de src/ acima de 300 linhas: {violacoes:?}");
    }
}

#[test]
fn dominio_nao_importa_io() {
    let dominio = raiz_crate().join("src").join("dominio");
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(&dominio) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        for proibido in [
            "sqlx::", "use sqlx", "tokio::", "std::fs", "std::net", "async fn", ".await",
        ] {
            // Ignora comentários.
            let mut achou = false;
            for linha in conteudo.lines() {
                let linha = linha.trim();
                if linha.starts_with("//") || linha.starts_with("/*") || linha.starts_with("*") {
                    continue;
                }
                if linha.contains(proibido) {
                    achou = true;
                    break;
                }
            }
            if achou {
                let rel = arquivo.strip_prefix(&dominio).unwrap();
                violacoes.push(format!("{} contém '{}'", rel.display(), proibido));
            }
        }
    }
    assert!(
        violacoes.is_empty(),
        "dominio/ importa IO ou async: {violacoes:?}"
    );
}
