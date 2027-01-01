//! Guarda de teto de 300 linhas para `wyd-captura`.
//!
//! Reprova, pelo nome do módulo, qualquer arquivo de `src/` acima do teto. A prova
//! sintética garante que 300 linhas passam e 301 reprovam.

use std::path::{Path, PathBuf};

const TETO_DE_LINHAS: usize = 300;

fn arquivos_rs(dir: &Path) -> Vec<PathBuf> {
    let mut arquivos = Vec::new();
    let mut pendentes = vec![dir.to_path_buf()];
    while let Some(pasta) = pendentes.pop() {
        let Ok(entradas) = std::fs::read_dir(&pasta) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if caminho.is_dir() {
                pendentes.push(caminho);
            } else if caminho.extension().is_some_and(|ext| ext == "rs") {
                arquivos.push(caminho);
            }
        }
    }
    arquivos.sort();
    arquivos
}

fn violacoes_de_teto(src: &Path, teto: usize) -> Vec<String> {
    let mut acima = Vec::new();
    for arquivo in arquivos_rs(src) {
        let texto = std::fs::read_to_string(&arquivo).expect("ler fonte");
        let linhas = texto.lines().count();
        if linhas > teto {
            let relativo = arquivo
                .strip_prefix(src)
                .unwrap_or(&arquivo)
                .to_string_lossy()
                .replace('\\', "/");
            acima.push(format!("{relativo} ({linhas} linhas)"));
        }
    }
    acima
}

#[test]
fn src_fica_no_teto_de_300_linhas() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let acima = violacoes_de_teto(&src, TETO_DE_LINHAS);
    assert!(
        acima.is_empty(),
        "arquivos de src/ acima do teto de {TETO_DE_LINHAS} linhas: {acima:?}"
    );
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-teto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    let src = raiz.join("src");
    std::fs::create_dir_all(src.join("dominio")).expect("cria src");
    std::fs::write(src.join("dominio/ok.rs"), "// ok\n".repeat(TETO_DE_LINHAS))
        .expect("escreve módulo no limite");
    std::fs::write(
        src.join("dominio/grande.rs"),
        "// linha\n".repeat(TETO_DE_LINHAS + 1),
    )
    .expect("escreve módulo acima do teto");

    let acima = violacoes_de_teto(&src, TETO_DE_LINHAS);
    assert_eq!(acima.len(), 1, "violações: {acima:?}");
    assert!(
        acima[0].contains("dominio/grande.rs (301 linhas)"),
        "{acima:?}"
    );
    assert!(!acima[0].contains("dominio/ok.rs"), "{acima:?}");
    let _ = std::fs::remove_dir_all(&raiz);
}
