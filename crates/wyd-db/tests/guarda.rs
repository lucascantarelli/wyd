//! Guarda de arquitetura do `wyd-db`.
//!
//! Reprova, por nome de módulo, qualquer arquivo de `src/` acima do teto de 300
//! linhas. Não há lista de exceção: quando um módulo passa do limite, ele é
//! dividido por responsabilidade em módulos irmãos.
//!
//! Também reprova `sqlx`, `PgPool`, `PgConnection` e `begin`/`commit` em
//! `dominio/`, `porta/` e `aplicacao/`: o SQL e o controle transacional ficam
//! no adaptador, como manda a tabela §4.2 e a decisão `D7`.

use std::fs;
use std::path::Path;

const TETO_LINHAS: usize = 300;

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
fn src_nenhum_arquivo_acima_de_300_linhas() {
    let src = raiz_crate().join("src");
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(&src) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        let linhas = conteudo.lines().count();
        if linhas > TETO_LINHAS {
            let rel = arquivo.strip_prefix(&src).unwrap();
            violacoes.push(format!("{} ({linhas} linhas)", rel.display()));
        }
    }
    assert!(
        violacoes.is_empty(),
        "arquivos de src/ acima de {TETO_LINHAS} linhas: {violacoes:?}"
    );
}

fn violacoes_de_sqlx(dir: &Path) -> Vec<String> {
    let mut violacoes = Vec::new();
    for arquivo in arquivos_rs(dir) {
        let conteudo = fs::read_to_string(&arquivo).unwrap();
        let codigo: String = conteudo
            .lines()
            .map(|linha| linha.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        let proibido = ["sqlx", "PgPool", "PgConnection", ".begin(", ".commit("];
        if proibido.iter().any(|termo| codigo.contains(termo)) {
            let rel = arquivo.strip_prefix(dir).unwrap();
            violacoes.push(rel.display().to_string());
        }
    }
    violacoes
}

#[test]
fn dominio_porta_aplicacao_sem_sqlx() {
    let src = raiz_crate().join("src");
    let mut violacoes = violacoes_de_sqlx(&src.join("dominio"));
    violacoes.extend(violacoes_de_sqlx(&src.join("porta")));
    violacoes.extend(violacoes_de_sqlx(&src.join("aplicacao")));
    assert!(
        violacoes.is_empty(),
        "SQL, driver ou transação fora do adaptador em dominio/, porta/ ou aplicacao/: {violacoes:?}"
    );
}
