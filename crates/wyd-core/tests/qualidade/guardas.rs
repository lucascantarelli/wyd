//! Guardas da `C6`: importação entre camadas, termos proibidos, dependências e teto de 300 linhas.
//!
//! Os testes leem `src/` e `Cargo.toml` com `std::fs` e reprovam pelo caminho do módulo.
//! Árvores e manifestos sintéticos provam que a guarda falha quando uma regra é violada.

use std::fs;
use std::path::{Path, PathBuf};

const TETO_DE_LINHAS: usize = 300;

const DEPENDENCIAS_DE_PRODUCAO: [&str; 1] = ["wyd-sim"];

const TERMOS_PROIBIDOS: [&str; 25] = [
    "sqlx",
    "tokio",
    "reqwest",
    "axum",
    "hyper",
    "diesel",
    "postgres",
    "sea_orm",
    "rusqlite",
    "actix_web",
    "warp",
    "std::net",
    "std::env",
    "std::fs",
    "std::process",
    "std::time",
    "std::io",
    "select",
    "insert",
    "update",
    "delete",
    "create table",
    "drop table",
    "alter table",
    "truncate table",
];

struct ArquivoFonte {
    caminho: String,
    conteudo: String,
}

struct Dependencia {
    secao: String,
    nome: String,
}

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) -> Result<(), String> {
    let entradas = fs::read_dir(dir).map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
    for entrada in entradas.filter_map(Result::ok) {
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida)?;
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
    Ok(())
}

fn carregar_src(raiz: &Path) -> Result<Vec<ArquivoFonte>, String> {
    let src = raiz.join("src");
    let mut caminhos = Vec::new();
    arquivos_rs(&src, &mut caminhos)?;
    caminhos.sort();
    if caminhos.is_empty() {
        return Err(format!("nenhum .rs em {}", src.display()));
    }
    caminhos
        .into_iter()
        .map(|caminho| {
            let relativo = caminho
                .strip_prefix(&src)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            let conteudo =
                fs::read_to_string(&caminho).map_err(|erro| format!("lê {relativo}: {erro}"))?;
            Ok(ArquivoFonte {
                caminho: relativo,
                conteudo,
            })
        })
        .collect()
}

/// Código de produção: blocos `#[cfg(test)]` ficam fora da guarda de importação e de termos.
fn producao(texto: &str) -> &str {
    texto.split("#[cfg(test)]").next().unwrap_or(texto)
}

fn camada_permitida(relativo: &str) -> Result<&'static [&'static str], String> {
    if relativo == "lib.rs" {
        return Ok(&["aplicacao", "dominio", "modelo", "porta", "sistema"]);
    }
    let primeiro = relativo.split('/').next().unwrap_or(relativo);
    let permitidas: &'static [&'static str] = match primeiro {
        "modelo" => &["modelo"],
        "dominio" => &["dominio", "modelo"],
        "porta" => &["porta", "modelo", "dominio"],
        "adaptador" => &["adaptador", "modelo", "porta"],
        "aplicacao" => &["aplicacao", "dominio", "modelo", "porta", "sistema"],
        "sistema" => &["sistema", "dominio", "modelo", "porta"],
        "ai" | "classes" | "combat" | "entities" | "quests" | "scene" | "skills" | "tick" => {
            &["aplicacao", "dominio", "modelo"]
        }
        outro => return Err(format!("camada sem regra de importação: {outro}")),
    };
    Ok(permitidas)
}

fn caminho_importado(codigo: &str) -> Option<&str> {
    let resto = codigo
        .strip_prefix("pub(crate) use ")
        .or_else(|| codigo.strip_prefix("pub use "))
        .or_else(|| codigo.strip_prefix("use "))?;
    let fim = resto.find([';', '{', ' ', '\t']).unwrap_or(resto.len());
    Some(resto[..fim].trim_end_matches("::"))
}

fn validar_importacao(relativo: &str, permitidas: &[&str], caminho: &str) -> Option<String> {
    if caminho.is_empty() {
        return None;
    }
    if caminho == "wyd_sim" || caminho.starts_with("wyd_sim::") {
        if relativo.starts_with("dominio/") {
            return None;
        }
        return Some(format!("importa {caminho} fora de dominio/"));
    }
    let mut partes = caminho.split("::");
    if partes.next() != Some("crate") {
        return None;
    }
    let Some(alvo) = partes.next() else {
        return Some(format!("importa {caminho} sem módulo interno"));
    };
    if relativo.starts_with("aplicacao/") && alvo == "adaptador" {
        if partes.next() == Some("memoria") {
            return None;
        }
        return Some(format!("importa {caminho} fora de adaptador::memoria"));
    }
    if !permitidas.contains(&alvo) {
        return Some(format!(
            "importa {caminho} (permitido: {})",
            permitidas.join(", ")
        ));
    }
    None
}

fn eh_identificador(caractere: char) -> bool {
    caractere.is_ascii_alphanumeric() || caractere == '_'
}

fn contem_termo(codigo: &str, termo: &str) -> bool {
    let mut inicio = 0;
    while let Some(posicao) = codigo[inicio..].find(termo) {
        let indice = inicio + posicao;
        let fim = indice + termo.len();
        let antes = codigo[..indice].chars().next_back();
        let depois = codigo[fim..].chars().next();
        if !antes.is_some_and(|c| eh_identificador(c) || c == '.')
            && !depois.is_some_and(eh_identificador)
        {
            return true;
        }
        inicio = fim;
    }
    false
}

fn violacoes_de_importacao(fontes: &[ArquivoFonte]) -> Result<Vec<String>, String> {
    let mut violacoes = Vec::new();
    for fonte in fontes {
        let permitidas = camada_permitida(&fonte.caminho)?;
        let codigo = producao(&fonte.conteudo);
        for (indice, linha) in codigo.lines().enumerate() {
            let sem_comentario = linha.split("//").next().unwrap_or(linha);
            if let Some(caminho) = caminho_importado(sem_comentario.trim()) {
                if let Some(violacao) = validar_importacao(&fonte.caminho, permitidas, caminho) {
                    violacoes.push(format!("{}:{} {violacao}", fonte.caminho, indice + 1));
                }
            }
            let minusculo = sem_comentario.to_ascii_lowercase();
            for termo in TERMOS_PROIBIDOS {
                if contem_termo(&minusculo, termo) {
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
    Ok(violacoes)
}

fn dependencias_declaradas(conteudo: &str) -> Vec<Dependencia> {
    let mut secao = String::new();
    let mut saida = Vec::new();
    for linha in conteudo.lines() {
        let codigo = linha.split('#').next().unwrap_or(linha).trim();
        if codigo.is_empty() {
            continue;
        }
        if codigo.starts_with('[') && codigo.ends_with(']') {
            secao = codigo.trim_matches(&['[', ']'][..]).to_string();
            continue;
        }
        let eh_dependencia = secao == "dependencies"
            || secao.starts_with("dependencies.")
            || secao == "dev-dependencies"
            || secao == "build-dependencies"
            || secao.ends_with(".dependencies");
        if eh_dependencia {
            if let Some((nome, _)) = codigo.split_once('=') {
                saida.push(Dependencia {
                    secao: secao.clone(),
                    nome: nome.trim().to_string(),
                });
            }
        }
    }
    saida
}

fn violacoes_de_dependencias(cargo_toml: &str) -> Vec<String> {
    let mut violacoes = Vec::new();
    for (indice, linha) in cargo_toml.lines().enumerate() {
        let sem_comentario = linha
            .split('#')
            .next()
            .unwrap_or(linha)
            .to_ascii_lowercase();
        for termo in TERMOS_PROIBIDOS {
            if contem_termo(&sem_comentario, termo) {
                violacoes.push(format!(
                    "Cargo.toml:{} usa termo proibido `{termo}`",
                    indice + 1
                ));
            }
        }
    }
    let mut declaradas = Vec::new();
    for dependencia in dependencias_declaradas(cargo_toml) {
        let producao = dependencia.secao == "dependencies"
            || dependencia.secao.starts_with("dependencies.")
            || dependencia.secao.ends_with(".dependencies");
        if !producao {
            continue;
        }
        if DEPENDENCIAS_DE_PRODUCAO.contains(&dependencia.nome.as_str()) {
            declaradas.push(dependencia.nome);
        } else {
            violacoes.push(format!(
                "Cargo.toml [dependencies] declara `{}` (permitido: {})",
                dependencia.nome,
                DEPENDENCIAS_DE_PRODUCAO.join(", ")
            ));
        }
    }
    for esperada in DEPENDENCIAS_DE_PRODUCAO {
        if !declaradas.iter().any(|nome| nome == esperada) {
            violacoes.push(format!(
                "Cargo.toml [dependencies] não declara `{esperada}`"
            ));
        }
    }
    violacoes.sort();
    violacoes.dedup();
    violacoes
}

fn violacoes_de_teto(fontes: &[ArquivoFonte], limite: usize) -> Vec<String> {
    fontes
        .iter()
        .filter_map(|fonte| {
            let linhas = fonte.conteudo.lines().count();
            (linhas > limite).then(|| format!("{} ({linhas} linhas)", fonte.caminho))
        })
        .collect()
}

fn raiz_do_crate() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn carregar_manifesto() -> String {
    let caminho = raiz_do_crate().join("Cargo.toml");
    fs::read_to_string(&caminho).unwrap_or_else(|erro| panic!("lê {}: {erro}", caminho.display()))
}

fn tem_violacao(violacoes: &[String], prefixo: &str, trecho: &str) -> bool {
    violacoes
        .iter()
        .any(|violacao| violacao.contains(prefixo) && violacao.contains(trecho))
}

#[test]
fn src_nao_quebra_importacao_entre_camadas() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-core");
    assert!(!fontes.is_empty(), "esperava fontes em src/");
    assert!(
        fontes.iter().any(|fonte| fonte.caminho.contains('/')),
        "a varredura precisa descer em subpastas"
    );
    let violacoes = violacoes_de_importacao(&fontes).expect("camadas com regra");
    assert!(
        violacoes.is_empty(),
        "importações fora da camada:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_importacao_reprova_camada_termo_e_sql() {
    let fontes = vec![
        ArquivoFonte {
            caminho: String::from("dominio/ruim.rs"),
            conteudo: String::from(
                "use crate::porta::eventos::Evento;\nuse sqlx::PgPool;\nuse std::net::TcpStream;\nlet _ = \"SELECT * FROM game.character\";\n// use crate::adaptador::Comentario;\n",
            ),
        },
        ArquivoFonte {
            caminho: String::from("modelo/ruim.rs"),
            conteudo: String::from("use crate::dominio::cena::Cena;\n"),
        },
        ArquivoFonte {
            caminho: String::from("porta/ruim.rs"),
            conteudo: String::from(
                "use crate::adaptador::memoria::barramento::BarramentoEmMemoria;\n",
            ),
        },
        ArquivoFonte {
            caminho: String::from("aplicacao/ruim.rs"),
            conteudo: String::from(
                "use crate::adaptador::outro::Coisa;\nuse tokio::runtime::Runtime;\n",
            ),
        },
        ArquivoFonte {
            caminho: String::from("dominio/combate/ok.rs"),
            conteudo: String::from("pub use wyd_sim::damage::damage_chain;\n"),
        },
    ];

    let violacoes = violacoes_de_importacao(&fontes).expect("camadas sintéticas com regra");
    assert!(
        tem_violacao(&violacoes, "dominio/ruim.rs:1", "crate::porta"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "dominio/ruim.rs:2", "sqlx"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "dominio/ruim.rs:3", "std::net"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "dominio/ruim.rs:4", "select"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "modelo/ruim.rs:1", "crate::dominio"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "porta/ruim.rs:1", "crate::adaptador"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "aplicacao/ruim.rs:1", "adaptador::memoria"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "aplicacao/ruim.rs:2", "tokio"),
        "{violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("dominio/combate/ok.rs")),
        "{violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("Comentario")),
        "{violacoes:?}"
    );
}

#[test]
fn src_fica_no_teto_de_300_linhas() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-core");
    let acima = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert!(
        acima.is_empty(),
        "módulos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let fontes = vec![
        ArquivoFonte {
            caminho: String::from("dominio/ok.rs"),
            conteudo: "// linha\n".repeat(TETO_DE_LINHAS),
        },
        ArquivoFonte {
            caminho: String::from("dominio/grande.rs"),
            conteudo: "// linha\n".repeat(TETO_DE_LINHAS + 1),
        },
    ];

    let acima = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert_eq!(acima.len(), 1, "violações: {acima:?}");
    assert!(
        acima[0].contains("dominio/grande.rs (301 linhas)"),
        "a guarda deve reprovar pelo nome: {acima:?}"
    );
    assert!(
        !acima[0].contains("dominio/ok.rs"),
        "o módulo no limite deve passar: {acima:?}"
    );
}

#[test]
fn dependencias_de_producao_ficam_so_em_wyd_sim() {
    let violacoes = violacoes_de_dependencias(&carregar_manifesto());
    assert!(
        violacoes.is_empty(),
        "Cargo.toml fora da fronteira do crate:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_dependencia_reprova_driver_e_dependencia_extra() {
    let sintetico = "\
[dependencies]
# comentário de manifesto
wyd-sim = { path = \"../wyd-sim\" }
serde = \"1\"

[dev-dependencies]
tokio = { version = \"1\" }

[target.'cfg(unix)'.dependencies]
rand = \"0.8\"
";

    let violacoes = violacoes_de_dependencias(sintetico);
    assert!(
        tem_violacao(&violacoes, "Cargo.toml", "serde")
            && violacoes
                .iter()
                .any(|violacao| violacao.contains("serde") && violacao.contains("permitido")),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "Cargo.toml", "tokio"),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|violacao| violacao.contains("rand") && violacao.contains("permitido")),
        "{violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("`wyd-sim`")),
        "{violacoes:?}"
    );
    assert!(
        violacoes_de_dependencias("[dependencies]\n")
            .iter()
            .any(|violacao| violacao.contains("não declara `wyd-sim`")),
        "o manifesto sem a dependência única deve reprovar"
    );
}
