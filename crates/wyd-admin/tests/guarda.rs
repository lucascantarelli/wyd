//! Guarda de arquitetura (P6) e de prazos SQL.
//!
//! Prova, por nome de módulo, que a reorganização em camadas não regrediu:
//! - nenhum arquivo de `src/` referencia `sqlx::` diretamente;
//! - nenhum arquivo de `src/` ultrapassa 300 linhas;
//! - nenhum arquivo de `src/dominio/` importa IO (`sqlx`, `tokio`, `std::fs`, `std::net`);
//! - os literais e constantes de prazo do caminho PostgreSQL de `wyd-db` batem com os
//!   prazos documentados e usados pelo `wyd-admin` (inclusive sob `--features pg`).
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

fn violacoes_de_teto(src: &Path, teto: usize) -> Vec<String> {
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(src) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        let linhas = conteudo.lines().count();
        if linhas > teto {
            let rel = arquivo.strip_prefix(src).unwrap();
            violacoes.push(format!(
                "{} ({linhas} linhas)",
                rel.display().to_string().replace('\\', "/")
            ));
        }
    }
    violacoes
}

#[test]
fn src_nenhum_arquivo_acima_de_300_linhas() {
    let src = raiz_crate().join("src");
    let violacoes = violacoes_de_teto(&src, 300);
    assert!(
        violacoes.is_empty(),
        "arquivos de src/ acima de 300 linhas: {violacoes:?}"
    );
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let raiz = std::env::temp_dir().join(format!("wyd-admin-teto-{}", std::process::id()));
    let _ = fs::remove_dir_all(&raiz);
    let src = raiz.join("src");
    fs::create_dir_all(src.join("dominio")).unwrap();
    fs::write(src.join("dominio/ok.rs"), "// ok\n".repeat(300)).unwrap();
    fs::write(src.join("dominio/grande.rs"), "// linha\n".repeat(301)).unwrap();

    let violacoes = violacoes_de_teto(&src, 300);
    assert_eq!(violacoes.len(), 1, "violações: {violacoes:?}");
    assert!(
        violacoes[0].contains("dominio/grande.rs (301 linhas)"),
        "{violacoes:?}"
    );
    assert!(!violacoes[0].contains("dominio/ok.rs"), "{violacoes:?}");
    let _ = fs::remove_dir_all(&raiz);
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

#[test]
fn prazos_sql_do_wyd_db_batem_com_o_documentado() {
    use std::time::Duration;
    use wyd_admin::adaptadores::saida::wyd_server::configuracao::PRAZO_CONTROLE;
    use wyd_admin::bootstrap::banco::PRAZO_TRANSACAO;

    assert_eq!(PRAZO_TRANSACAO, Duration::from_secs(2));
    assert_eq!(PRAZO_CONTROLE, Duration::from_millis(1500));
    assert_eq!(wyd_db::porta::conteudo::PRAZO, Duration::from_secs(2));

    let postgres = raiz_crate()
        .join("..")
        .join("wyd-db")
        .join("src")
        .join("adaptador")
        .join("postgres");
    let mut ocorrencias = Vec::new();
    let mut encontrados: Vec<(String, usize, &'static str)> = Vec::new();
    for dir in [postgres.join("gateway"), postgres.join("core_repository")] {
        let mut arquivos = arquivos_rs(&dir);
        arquivos.sort();
        for arquivo in arquivos {
            let conteudo = fs::read_to_string(&arquivo).unwrap();
            let rel = arquivo
                .strip_prefix(&postgres)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            for (indice, linha) in conteudo.lines().enumerate() {
                let linha = linha.trim();
                if linha.starts_with("//") || linha.starts_with("/*") || linha.starts_with("*") {
                    continue;
                }
                let minuscula = linha.to_ascii_lowercase();
                for (nome, esperado) in [("statement_timeout", "2s"), ("lock_timeout", "1500ms")] {
                    let prefixo = format!("set local {nome}");
                    for (inicio, _) in minuscula.match_indices(&prefixo) {
                        let pos = inicio + prefixo.len();
                        let depois = linha[pos..]
                            .split_once('=')
                            .unwrap_or_else(|| {
                                panic!("{rel}:{} tem SET LOCAL {nome} sem '='", indice + 1)
                            })
                            .1
                            .trim_start();
                        let valor = depois
                            .strip_prefix('\'')
                            .and_then(|resto| resto.split_once('\''))
                            .map(|(valor, _)| valor)
                            .unwrap_or_else(|| {
                                panic!(
                                    "{rel}:{} tem SET LOCAL {nome} sem valor entre aspas",
                                    indice + 1
                                )
                            });
                        encontrados.push((rel.clone(), indice + 1, nome));
                        ocorrencias.push((
                            format!("{rel}:{}", indice + 1),
                            nome,
                            valor.to_string(),
                            esperado,
                        ));
                    }
                }
            }
        }
    }

    let mut arquivos: Vec<String> = encontrados
        .iter()
        .map(|(arquivo, _, _)| arquivo.clone())
        .collect();
    arquivos.sort();
    arquivos.dedup();
    for arquivo in &arquivos {
        let linha = encontrados
            .iter()
            .find(|(atual, _, _)| atual == arquivo)
            .map(|(_, linha, _)| *linha)
            .unwrap();
        for nome in ["statement_timeout", "lock_timeout"] {
            assert!(
                encontrados
                    .iter()
                    .any(|(atual, _, atual_nome)| atual == arquivo && *atual_nome == nome),
                "{arquivo}:{linha}: literal SET LOCAL {nome} ausente"
            );
        }
    }

    let linha_de_abertura = |arquivo: &str| -> usize {
        fs::read_to_string(postgres.join(arquivo))
            .ok()
            .and_then(|texto| {
                texto
                    .lines()
                    .position(|linha| linha.contains(".begin()"))
                    .map(|indice| indice + 1)
            })
            .unwrap_or(1)
    };
    for obrigatorio in [
        "gateway/controle/helpers.rs",
        "gateway/moderacao/mod.rs",
        "core_repository/commit/mod.rs",
    ] {
        assert!(
            encontrados
                .iter()
                .any(|(arquivo, _, _)| arquivo == obrigatorio),
            "{obrigatorio}:{}: nenhum literal SET LOCAL encontrado",
            linha_de_abertura(obrigatorio)
        );
    }

    let divergentes: Vec<_> = ocorrencias
        .into_iter()
        .filter(|(_, _, valor, esperado)| valor != esperado)
        .map(|(local, nome, valor, esperado)| {
            format!("{local}: SET LOCAL {nome} = '{valor}' (esperado '{esperado}')")
        })
        .collect();
    assert!(
        divergentes.is_empty(),
        "timeouts SQL divergem do documentado: {divergentes:?}"
    );
}
