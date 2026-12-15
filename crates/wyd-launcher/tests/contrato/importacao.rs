//! Guardas da `L6`: importações entre camadas, fronteira da UI e teto de 300 linhas.
//!
//! A varredura lê os fontes versionados com `std::fs` (o teste é de fora das camadas) e
//! reprova pelo caminho do módulo. `modelo`, `dominio` e `aplicacao` não importam
//! `adaptador` nem `api`; a janela só importa `wyd_launcher::api`; nenhum arquivo de `src/`
//! passa de 300 linhas.

use std::path::{Path, PathBuf};

const TETO_DE_LINHAS: usize = 300;

fn arquivos_rust(dir: &Path) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    let mut pendentes = vec![dir.to_path_buf()];
    while let Some(atual) = pendentes.pop() {
        for entrada in std::fs::read_dir(&atual).expect("ler diretório da guarda") {
            let caminho = entrada.expect("entrada da guarda").path();
            if caminho.is_dir() {
                pendentes.push(caminho);
            } else if caminho.extension().is_some_and(|ext| ext == "rs") {
                saida.push(caminho);
            }
        }
    }
    saida.sort();
    saida
}

fn relativo(raiz: &Path, caminho: &Path) -> String {
    caminho
        .strip_prefix(raiz)
        .unwrap_or(caminho)
        .to_string_lossy()
        .replace('\\', "/")
}

fn violacoes_de_importacao(raiz: &Path, camadas: &[&str], proibidos: &[&str]) -> Vec<String> {
    let mut violacoes = Vec::new();
    let mut visitados = 0_usize;
    for camada in camadas {
        let dir = raiz.join("src").join(camada);
        let arquivos = arquivos_rust(&dir);
        assert!(
            !arquivos.is_empty(),
            "esperava arquivos em src/{camada}, li 0"
        );
        for arquivo in arquivos {
            visitados += 1;
            let nome = relativo(raiz, &arquivo);
            let texto = std::fs::read_to_string(&arquivo).expect("ler fonte da camada");
            for (numero, linha) in texto.lines().enumerate() {
                let codigo = linha.trim();
                // Comentários podem citar as camadas que o módulo não importa.
                if codigo.starts_with("//") {
                    continue;
                }
                for proibido in proibidos {
                    if codigo.contains(proibido) {
                        violacoes.push(format!("{nome}:{} usa `{proibido}`: {codigo}", numero + 1));
                    }
                }
            }
        }
    }
    assert!(
        visitados >= camadas.len(),
        "esperava arquivos nas camadas {camadas:?}, li {visitados}"
    );
    violacoes
}

#[test]
fn modelo_dominio_e_aplicacao_nao_importam_adaptador_nem_api() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let proibidos = ["crate::adaptador", "adaptador::", "crate::api", "api::"];
    let violacoes = violacoes_de_importacao(raiz, &["modelo", "dominio", "aplicacao"], &proibidos);
    assert!(
        violacoes.is_empty(),
        "importação proibida entre camadas:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn ui_so_importa_api_do_launcher() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = raiz.join("../wyd-launcher-ui/src");
    let arquivos = arquivos_rust(&ui);
    assert!(
        !arquivos.is_empty(),
        "esperava arquivos em wyd-launcher-ui/src"
    );
    let mut violacoes = Vec::new();
    let mut imports = 0_usize;
    for arquivo in arquivos {
        let nome = relativo(raiz, &arquivo);
        let texto = std::fs::read_to_string(&arquivo).expect("ler fonte da UI");
        for (numero, linha) in texto.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            let mut resto = codigo;
            while let Some(posicao) = resto.find("wyd_launcher") {
                let apos = &resto[posicao..];
                if apos.starts_with("wyd_launcher::api::") || apos == "wyd_launcher::api" {
                    imports += 1;
                } else {
                    violacoes.push(format!(
                        "{nome}:{} importa o launcher fora de `api`: {codigo}",
                        numero + 1
                    ));
                }
                resto = &apos["wyd_launcher".len()..];
            }
        }
    }
    assert!(
        violacoes.is_empty(),
        "a UI só pode importar `wyd_launcher::api`:\n{}",
        violacoes.join("\n")
    );
    assert!(
        imports > 0,
        "esperava ao menos uma importação de `wyd_launcher::api` na UI"
    );
}

#[test]
fn nenhum_arquivo_de_src_passa_de_300_linhas() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let arquivos = arquivos_rust(&raiz.join("src"));
    assert!(!arquivos.is_empty(), "esperava arquivos em src/");
    let mut acima = Vec::new();
    for arquivo in arquivos {
        let nome = relativo(raiz, &arquivo);
        let texto = std::fs::read_to_string(&arquivo).expect("ler fonte");
        let linhas = texto.lines().count();
        if linhas > TETO_DE_LINHAS {
            acima.push(format!("{nome} ({linhas} linhas)"));
        }
    }
    assert!(
        acima.is_empty(),
        "arquivos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );
}
