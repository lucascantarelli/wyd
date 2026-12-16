//! Guardas da `L6`: prova da importação entre camadas, fronteira da UI e teto de 300 linhas.
//!
//! A varredura lê os fontes versionados com `std::fs` (o teste é de fora das camadas) e
//! reprova pelo caminho do módulo. A varredura atual de `modelo`, `dominio` e `aplicacao`
//! fica em `modelo_dominio.rs`/`aplicacao.rs`; aqui se prova que a guarda reprova pelo
//! nome em árvore sintética, que a janela só importa `wyd_launcher::api` e que nenhum
//! arquivo de `src/` passa de 300 linhas (com prova sintética do teto).

use std::path::Path;

use super::modelo_dominio::{arquivos_rust, relativo, violacoes_de_pureza};

const TETO_DE_LINHAS: usize = 300;

fn violacoes_da_ui(raiz: &Path, ui: &Path) -> (usize, Vec<String>) {
    let arquivos = arquivos_rust(ui);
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
                // `wyd_launcher_ui` é o próprio crate da janela (a lib testável), não o
                // launcher; a fronteira vale para `wyd_launcher::*` fora de `api`.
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
                if api_valida {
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
    (imports, violacoes)
}

fn arquivos_acima_do_teto(raiz: &Path) -> (usize, Vec<String>) {
    let arquivos = arquivos_rust(&raiz.join("src"));
    let mut acima = Vec::new();
    for arquivo in &arquivos {
        let nome = relativo(raiz, arquivo);
        let texto = std::fs::read_to_string(arquivo).expect("ler fonte");
        let linhas = texto.lines().count();
        if linhas > TETO_DE_LINHAS {
            acima.push(format!("{nome} ({linhas} linhas)"));
        }
    }
    (arquivos.len(), acima)
}

#[test]
fn modelo_dominio_e_aplicacao_nao_importam_adaptador_nem_api() {
    let tmp = tempfile::tempdir().expect("temporário");
    let camada = tmp.path().join("src/modelo");
    std::fs::create_dir_all(&camada).expect("criar camada");
    std::fs::write(
        camada.join("ruim.rs"),
        "use crate::api::Api;\nuse crate::adaptador::http::FonteHttp;\n// crate::api em comentário não conta\n",
    )
    .expect("escrever fonte");
    let (visitados, violacoes) = violacoes_de_pureza(&tmp.path().join("src"), &["modelo"]);
    assert_eq!(visitados, 1);
    assert_eq!(violacoes.len(), 4, "violações: {violacoes:?}");
    assert!(
        violacoes.iter().all(|v| v.starts_with("modelo/ruim.rs:")),
        "a guarda deve reprovar pelo nome do módulo: {violacoes:?}"
    );
    assert!(violacoes.iter().any(|v| v.contains("crate::api")));
    assert!(violacoes.iter().all(|v| !v.contains("comentário")));
}

#[test]
fn ui_so_importa_api_do_launcher() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = raiz.join("../wyd-launcher-ui/src");
    let (imports, violacoes) = violacoes_da_ui(raiz, &ui);
    assert!(
        violacoes.is_empty(),
        "a UI só pode importar `wyd_launcher::api`:\n{}",
        violacoes.join("\n")
    );
    assert!(
        imports > 0,
        "esperava ao menos uma importação de `wyd_launcher::api` na UI"
    );

    let tmp = tempfile::tempdir().expect("temporário");
    let ui = tmp.path().join("src");
    std::fs::create_dir_all(&ui).expect("criar UI");
    std::fs::write(
        ui.join("main.rs"),
        "use wyd_launcher::api;\nuse wyd_launcher::api::{Api, ErroApi};\nuse wyd_launcher::dominio::TrustStore;\nuse wyd_launcher::api_extra;\nuse wyd_launcher_ui::estado::EstadoDto;\n// use wyd_launcher::dominio::TrustStore;\n",
    )
    .expect("escrever UI");
    let (imports, violacoes) = violacoes_da_ui(tmp.path(), &ui);
    assert_eq!(imports, 2, "as duas formas válidas contam");
    assert_eq!(violacoes.len(), 2, "violações: {violacoes:?}");
    assert!(violacoes[0].contains("src/main.rs:3"), "{}", violacoes[0]);
    assert!(violacoes[1].contains("src/main.rs:4"), "{}", violacoes[1]);
    assert!(violacoes.iter().all(|v| v.contains("fora de `api`")));
}

#[test]
fn nenhum_arquivo_de_src_passa_de_300_linhas() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (visitados, acima) = arquivos_acima_do_teto(raiz);
    assert!(visitados > 0, "esperava arquivos em src/");
    assert!(
        acima.is_empty(),
        "arquivos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );

    let tmp = tempfile::tempdir().expect("temporário");
    let src = tmp.path().join("src");
    std::fs::create_dir_all(&src).expect("criar src");
    std::fs::write(src.join("ok.rs"), "fn ok() {}\n".repeat(TETO_DE_LINHAS)).expect("ok");
    std::fs::write(
        src.join("grande.rs"),
        "fn grande() {}\n".repeat(TETO_DE_LINHAS + 1),
    )
    .expect("grande");
    let (_, acima) = arquivos_acima_do_teto(tmp.path());
    assert_eq!(acima.len(), 1, "violações: {acima:?}");
    assert!(
        acima[0].contains("src/grande.rs (301 linhas)"),
        "a guarda deve reprovar pelo nome: {acima:?}"
    );
}
