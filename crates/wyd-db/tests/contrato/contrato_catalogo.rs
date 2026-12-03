//! Alvo `contrato_catalogo` — o catálogo de banco contra os `CREATE TABLE` da série.
//!
//! A issue WYDDB-029 pede uma prova que não abra PostgreSQL: a série viva é lida como texto, o
//! catálogo é lido como texto e a comparação reprova tabela ausente, schema divergente, arquivo
//! divergente e página do dicionário sem a nota (`## Papel`). A saída nomeia a tabela e a página.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
struct LinhaCatalogo {
    tabela: String,
    arquivo: String,
    pagina: String,
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn serie() -> BTreeMap<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut map = BTreeMap::new();
    let mut arquivos: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("diretório de migrations")
        .map(|entrada| entrada.expect("entrada de migrations").path())
        .filter(|caminho| caminho.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    arquivos.sort();

    for caminho in arquivos {
        let nome = caminho
            .file_name()
            .and_then(|nome| nome.to_str())
            .expect("nome de migration")
            .to_string();
        let texto = fs::read_to_string(&caminho).expect("ler migration");
        for linha in texto.lines() {
            let linha = linha.trim_start();
            let Some(resto) = linha.strip_prefix("CREATE TABLE ") else {
                continue;
            };
            let tabela = resto
                .split(|c: char| c.is_whitespace() || c == '(')
                .next()
                .expect("nome da tabela")
                .to_string();
            assert!(
                tabela.contains('.'),
                "{nome}: CREATE TABLE sem schema: {tabela}"
            );
            let anterior = map.insert(tabela.clone(), nome.clone());
            assert!(
                anterior.is_none(),
                "{nome}: tabela {tabela} criada duas vezes (antes em {anterior:?})"
            );
        }
    }
    map
}

fn ler_catalogo(texto: &str) -> Vec<LinhaCatalogo> {
    let mut linhas = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        if !linha.starts_with("| `") {
            continue;
        }
        let celulas: Vec<&str> = linha.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(celulas.len(), 3, "linha de catálogo inválida: {linha}");
        let tabela = celulas[0].trim_matches('`').to_string();
        let arquivo = celulas[1].trim_matches('`').to_string();
        let pagina = celulas[2]
            .split_once("](")
            .and_then(|(_, resto)| resto.strip_suffix(')'))
            .unwrap_or_else(|| panic!("página sem link Markdown: {linha}"))
            .to_string();
        linhas.push(LinhaCatalogo {
            tabela,
            arquivo,
            pagina,
        });
    }
    linhas
}

/// Compara as duas fontes e devolve todos os problemas encontrados, sem parar no primeiro.
fn conferir(
    serie: &BTreeMap<String, String>,
    catalogo: &[LinhaCatalogo],
    dicionario: &Path,
) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut vistos = BTreeMap::new();

    for linha in catalogo {
        if let Some(anterior) = vistos.insert(linha.tabela.clone(), linha.pagina.clone()) {
            problemas.push(format!(
                "{}: tabela repetida no catálogo (também em {anterior})",
                linha.tabela
            ));
            continue;
        }
        match serie.get(&linha.tabela) {
            None => problemas.push(format!(
                "{}: tabela do catálogo não existe na série (página {})",
                linha.tabela, linha.pagina
            )),
            Some(arquivo) if arquivo != &linha.arquivo => problemas.push(format!(
                "{}: arquivo divergente: catálogo diz {}, série diz {arquivo} (página {})",
                linha.tabela, linha.arquivo, linha.pagina
            )),
            Some(_) => {}
        }

        let pagina = dicionario.join(&linha.pagina);
        let Ok(texto) = fs::read_to_string(&pagina) else {
            problemas.push(format!(
                "{}: página do dicionário ausente: {}",
                linha.tabela,
                pagina.display()
            ));
            continue;
        };
        let nota = texto
            .split_once("## Papel")
            .map(|(_, resto)| resto.trim_start())
            .unwrap_or("");
        if nota.is_empty() || nota.starts_with('#') {
            problemas.push(format!(
                "{}: página sem nota em ## Papel: {}",
                linha.tabela,
                pagina.display()
            ));
        }
    }

    for tabela in serie.keys() {
        if !vistos.contains_key(tabela) {
            problemas.push(format!("{tabela}: tabela da série ausente do catálogo"));
        }
    }

    problemas
}

#[test]
fn catalogo_vivo_bate_com_a_serie_e_com_as_paginas() {
    let raiz = raiz();
    let caminho_catalogo =
        raiz.join("wyd-docs/docs/sistemas/wyd-db/dicionario-dados/banco-catalogo.md");
    let texto = fs::read_to_string(&caminho_catalogo).expect("ler banco-catalogo.md");
    let catalogo = ler_catalogo(&texto);
    let problemas = conferir(
        &serie(),
        &catalogo,
        &raiz.join("wyd-docs/docs/sistemas/wyd-db/dicionario-dados"),
    );
    assert!(
        problemas.is_empty(),
        "catálogo divergente ({} problema(s)):\n{}",
        problemas.len(),
        problemas.join("\n")
    );
    assert_eq!(catalogo.len(), 109, "o catálogo deve listar as 109 tabelas");
}

#[test]
fn reprova_tabela_ausente_do_catalogo() {
    let serie = BTreeMap::from([(
        "portal.person".to_string(),
        "0003_portal_person.sql".to_string(),
    )]);
    let catalogo = vec![LinhaCatalogo {
        tabela: "portal.person".to_string(),
        arquivo: "0003_portal_person.sql".to_string(),
        pagina: "gerado/person.md".to_string(),
    }];
    let serie_maior = BTreeMap::from([
        (
            "portal.person".to_string(),
            "0003_portal_person.sql".to_string(),
        ),
        (
            "game.account".to_string(),
            "0005_game_account.sql".to_string(),
        ),
    ]);
    let problemas = conferir(&serie_maior, &catalogo, Path::new("."));
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("game.account: tabela da série ausente")),
        "{problemas:?}"
    );
    assert!(conferir(&serie, &catalogo, Path::new("."))
        .iter()
        .any(|p| p.contains("página")));
}

#[test]
fn reprova_schema_divergente() {
    let serie = BTreeMap::from([(
        "portal.person".to_string(),
        "0003_portal_person.sql".to_string(),
    )]);
    let catalogo = vec![LinhaCatalogo {
        tabela: "game.person".to_string(),
        arquivo: "0003_portal_person.sql".to_string(),
        pagina: "gerado/person.md".to_string(),
    }];
    let problemas = conferir(&serie, &catalogo, Path::new("."));
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("game.person") && p.contains("não existe na série")),
        "{problemas:?}"
    );
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("portal.person: tabela da série ausente")),
        "{problemas:?}"
    );
}

#[test]
fn reprova_pagina_sem_nota() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("gerado")).expect("criar gerado");
    fs::write(dir.path().join("gerado/person.md"), "# sem nota\n").expect("escrever página");
    let serie = BTreeMap::from([(
        "portal.person".to_string(),
        "0003_portal_person.sql".to_string(),
    )]);
    let catalogo = vec![LinhaCatalogo {
        tabela: "portal.person".to_string(),
        arquivo: "0003_portal_person.sql".to_string(),
        pagina: "gerado/person.md".to_string(),
    }];
    let problemas = conferir(&serie, &catalogo, dir.path());
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("sem nota em ## Papel") && p.contains("gerado/person.md")),
        "{problemas:?}"
    );
}
