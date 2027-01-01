//! Teto de 300 linhas dos módulos de `src/` do `wyd-server`.

use std::path::{Path, PathBuf};

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for entrada in entradas.filter_map(Result::ok) {
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida);
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
}

fn modulos_acima_do_teto(raiz: &Path, teto: usize) -> Result<(), String> {
    let mut arquivos = Vec::new();
    arquivos_rs(raiz, &mut arquivos);
    arquivos.sort();
    if arquivos.is_empty() {
        return Err(format!("nenhum .rs em {}", raiz.display()));
    }
    let mut acima = Vec::new();
    for caminho in arquivos {
        let texto = std::fs::read_to_string(&caminho)
            .map_err(|erro| format!("lê {}: {erro}", caminho.display()))?;
        let linhas = texto.lines().count();
        if linhas > teto {
            let relativo = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            acima.push(format!("{relativo} ({linhas} linhas)"));
        }
    }
    if acima.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "módulos acima de {teto} linhas: {}",
            acima.join(", ")
        ))
    }
}

struct PastaTemporaria(PathBuf);

impl PastaTemporaria {
    fn nova(nome: &str) -> Self {
        let caminho =
            std::env::temp_dir().join(format!("wyd-server-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&caminho);
        std::fs::create_dir_all(&caminho).expect("cria pasta temporária");
        Self(caminho)
    }
}

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn nenhum_modulo_passou_de_300_linhas() {
    modulos_acima_do_teto(&src(), 300).unwrap_or_else(|erro| panic!("{erro}"));
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let pasta = PastaTemporaria::nova("teto");
    std::fs::create_dir_all(pasta.0.join("dominio")).expect("cria dominio");
    std::fs::write(pasta.0.join("dominio/ok.rs"), "// ok\n".repeat(300))
        .expect("escreve módulo no limite");
    std::fs::write(pasta.0.join("dominio/grande.rs"), "// linha\n".repeat(301))
        .expect("escreve módulo acima do teto");

    let erro = modulos_acima_do_teto(&pasta.0, 300).expect_err("teto deveria reprovar");
    assert!(erro.contains("dominio/grande.rs (301 linhas)"), "{erro}");
    assert!(!erro.contains("dominio/ok.rs"), "{erro}");
}
