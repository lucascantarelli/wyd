//! Guardas da `U6`: fronteira de importação da UI e teto de 300 linhas por módulo.
//!
//! Os testes leem os fontes versionados com `std::fs` e reprovam pelo caminho do módulo.
//! Cada guarda também roda em árvore sintética para provar que a reprovação cita o nome
//! do arquivo errado e não depende de um caso real quebrado.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const TETO_DE_LINHAS: usize = 300;

fn arquivos_rust(raiz: &Path) -> Vec<PathBuf> {
    let mut arquivos = Vec::new();
    let mut pendentes = vec![raiz.to_path_buf()];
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

fn relativo(raiz: &Path, arquivo: &Path) -> String {
    arquivo
        .strip_prefix(raiz)
        .unwrap_or(arquivo)
        .display()
        .to_string()
        .replace('\\', "/")
}

fn temporario(nome: &str) -> PathBuf {
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("relógio do sistema")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "wyd-launcher-ui-{nome}-{}-{agora}",
        std::process::id()
    ))
}

fn violacoes_de_importacao(raiz: &Path, src: &Path) -> Vec<String> {
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rust(src) {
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
                let crate_proprio = apos.strip_prefix("wyd_launcher_ui").is_some_and(|resto| {
                    !resto.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                });
                if crate_proprio {
                    resto = &apos["wyd_launcher".len()..];
                    continue;
                }
                let resto_api = apos.strip_prefix("wyd_launcher::api");
                let api_valida = resto_api.is_some_and(|resto| {
                    !resto.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                });
                if !api_valida {
                    violacoes.push(format!(
                        "{nome}:{} importa o launcher fora de `api`: {codigo}",
                        numero + 1
                    ));
                }
                resto = &apos["wyd_launcher".len()..];
            }
            let importa_crate_tauri = codigo.starts_with("use tauri");
            let importa_borda = codigo.contains("adaptador::tauri");
            let na_borda = nome.ends_with("adaptador/tauri.rs");
            if (importa_crate_tauri && !na_borda)
                || (importa_borda && !na_borda && nome != "src/main.rs")
            {
                violacoes.push(format!(
                    "{nome}:{} importa Tauri fora de `adaptador/tauri.rs` ou da composição: {codigo}",
                    numero + 1
                ));
            }
        }
    }
    violacoes
}

fn modulos_acima_do_teto(raiz: &Path) -> (usize, Vec<String>) {
    let arquivos = arquivos_rust(&raiz.join("src"));
    let mut acima = Vec::new();
    for arquivo in &arquivos {
        let nome = relativo(raiz, arquivo);
        let texto = std::fs::read_to_string(arquivo).expect("ler fonte da UI");
        let linhas = texto.lines().count();
        if linhas > TETO_DE_LINHAS {
            acima.push(format!("{nome} ({linhas} linhas)"));
        }
    }
    (arquivos.len(), acima)
}

#[test]
fn ui_so_importa_api_do_launcher_e_a_borda_tauri_fica_no_adaptador() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = raiz.join("src");
    let violacoes = violacoes_de_importacao(raiz, &src);
    assert!(
        violacoes.is_empty(),
        "a UI só pode importar `wyd_launcher::api` e só `adaptador/tauri.rs` importa Tauri:\n{}",
        violacoes.join("\n")
    );

    let tmp = temporario("importacao");
    let src_tmp = tmp.join("src");
    std::fs::create_dir_all(src_tmp.join("comandos")).expect("criar UI sintética");
    std::fs::write(
        src_tmp.join("comandos/ruim.rs"),
        "use wyd_launcher::api::Api;\nuse wyd_launcher::dominio::TrustStore;\nuse tauri::State;\n// use wyd_launcher::dominio::Comentario;\n",
    )
    .expect("escrever fonte sintética");
    let violacoes = violacoes_de_importacao(&tmp, &src_tmp);
    assert_eq!(violacoes.len(), 2, "violações: {violacoes:?}");
    assert!(
        violacoes
            .iter()
            .all(|v| v.starts_with("src/comandos/ruim.rs:")),
        "a guarda deve reprovar pelo nome do módulo: {violacoes:?}"
    );
    assert!(violacoes.iter().any(|v| v.contains("fora de `api`")));
    assert!(violacoes
        .iter()
        .any(|v| v.contains("fora de `adaptador/tauri.rs`")));
    assert!(violacoes.iter().all(|v| !v.contains("Comentario")));
    let _ = std::fs::remove_dir_all(tmp);
}

#[test]
fn nenhum_modulo_de_src_passa_de_300_linhas() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (visitados, acima) = modulos_acima_do_teto(raiz);
    assert!(visitados > 0, "esperava arquivos em src/");
    assert!(
        acima.is_empty(),
        "módulos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );

    let tmp = temporario("teto");
    let src = tmp.join("src");
    std::fs::create_dir_all(src.join("comandos")).expect("criar src sintético");
    std::fs::write(src.join("ok.rs"), "fn ok() {}\n".repeat(TETO_DE_LINHAS)).expect("ok");
    std::fs::write(
        src.join("comandos/grande.rs"),
        "fn grande() {}\n".repeat(TETO_DE_LINHAS + 1),
    )
    .expect("grande");
    let (_, acima) = modulos_acima_do_teto(&tmp);
    assert_eq!(acima.len(), 1, "violações: {acima:?}");
    assert!(
        acima[0].contains("src/comandos/grande.rs (301 linhas)"),
        "a guarda deve reprovar pelo nome: {acima:?}"
    );
    let _ = std::fs::remove_dir_all(tmp);
}

#[test]
fn apenas_a_borda_de_adaptador_registra_comandos_tauri() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = raiz.join("src");
    let mut registros: Vec<String> = Vec::new();
    for arquivo in arquivos_rust(&src) {
        let nome = relativo(raiz, &arquivo);
        let texto = std::fs::read_to_string(&arquivo).expect("ler fonte da UI");
        let quantidade = texto.matches("#[tauri::command]").count();
        if quantidade > 0 {
            registros.push(format!("{nome}: {quantidade}"));
        }
    }
    assert_eq!(registros, vec!["src/adaptador/tauri.rs: 5"]);
}
