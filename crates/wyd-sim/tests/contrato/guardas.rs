//! Guardas da `S5`: ausência de IO no caminho de simulação e teto de 300 linhas.
//!
//! O teste lê `src/`, `tests/` e `Cargo.toml` com `std::fs` (fora das camadas do crate) e
//! reprova pelo caminho do módulo. A varredura de IO vale só para `src/` — os testes leem
//! fixtures de propósito; o teto de 300 vale para `src/` e `tests/`.

use std::fs;

use wyd_sim::cenario::{executar, hash_hex, Cenario};

#[path = "guardas/regras.rs"]
mod regras;

use regras::{
    carregar_arvore, fonte, raiz_do_crate, violacoes_de_dependencias, violacoes_de_io,
    violacoes_de_teto, TETO_DE_LINHAS,
};

#[test]
fn caminho_de_simulacao_nao_faz_io_nem_usa_rede_ou_processo() {
    let raiz = raiz_do_crate();
    let fontes = carregar_arvore(raiz, &["src"]).expect("lê src do wyd-sim");
    assert!(
        fontes.iter().any(|fonte| fonte.caminho.contains('/')),
        "a varredura precisa descer em subpastas"
    );
    let violacoes = violacoes_de_io(&fontes);
    assert!(
        violacoes.is_empty(),
        "IO ou dependência externa no caminho de simulação:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_io_reprova_por_modulo_e_ignora_comentario_e_cfg_test() {
    let fontes = vec![
        fonte(
            "src/cenario/ruim.rs",
            "use std::fs::File;\nuse std::net::TcpStream;\nuse reqwest::Client;\nfn x() { let _ = std::process::Command::new(\"sh\"); println!(\"oi\"); }\n// use std::fs::File;\n#[cfg(test)]\nmod testes { use std::fs; }\n".to_string(),
        ),
        fonte(
            "src/cenario/relatorio/ok.rs",
            "use std::fmt::Write as _;\nfn ok() {}\n".to_string(),
        ),
    ];
    let violacoes = violacoes_de_io(&fontes);
    assert!(
        violacoes
            .iter()
            .any(|v| v.contains("src/cenario/ruim.rs:1") && v.contains("std::fs")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|v| v.contains("src/cenario/ruim.rs:2") && v.contains("std::net")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|v| v.contains("src/cenario/ruim.rs:3") && v.contains("reqwest")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|v| v.contains("src/cenario/ruim.rs:4") && v.contains("std::process")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|v| v.contains("src/cenario/ruim.rs:4") && v.contains("println!")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .all(|v| !v.contains("src/cenario/relatorio/ok.rs")),
        "{violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .all(|v| !v.contains(":5 ") && !v.contains(":7 ")),
        "{violacoes:?}"
    );
}

#[test]
fn manifesto_de_producao_nao_declara_dependencias() {
    let raiz = raiz_do_crate();
    let manifesto = fs::read_to_string(raiz.join("Cargo.toml")).expect("lê Cargo.toml");
    let violacoes = violacoes_de_dependencias(&manifesto);
    assert!(
        violacoes.is_empty(),
        "dependência de produção no manifesto:\n{}",
        violacoes.join("\n")
    );
    assert!(
        manifesto.contains("[dev-dependencies]") && manifesto.contains("serde_json"),
        "serde_json deve seguir só em dev-dependencies"
    );
}

#[test]
fn guarda_de_dependencia_reprova_dependencia_de_producao() {
    let sintetico = "[dependencies]\ntokio = \"1\"\n\n[dev-dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dependencies]\nrand = \"0.8\"\n";
    let violacoes = violacoes_de_dependencias(sintetico);
    assert_eq!(
        violacoes,
        vec![
            "Cargo.toml:2 declara dependência de produção `tokio`",
            "Cargo.toml:8 declara dependência de produção `rand`",
        ]
    );
    assert!(
        violacoes_de_dependencias("[dev-dependencies]\nserde_json = \"1\"\n").is_empty(),
        "dev-dependencies não entram no caminho de simulação"
    );
}

#[test]
fn nenhum_modulo_da_biblioteca_nem_dos_testes_passou_de_300_linhas() {
    let raiz = raiz_do_crate();
    let fontes = carregar_arvore(raiz, &["src", "tests"]).expect("lê src e tests");
    assert!(
        fontes.iter().any(|fonte| fonte.caminho.starts_with("src/")),
        "esperava módulos em src/"
    );
    assert!(
        fontes
            .iter()
            .any(|fonte| fonte.caminho.starts_with("tests/")),
        "esperava testes em tests/"
    );
    let acima = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert!(
        acima.is_empty(),
        "módulos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );
}

#[test]
fn guarda_de_teto_reprova_por_nome_e_repeticao_e_deterministica() {
    let fontes = vec![
        fonte(
            "tests/cenario/grande.rs",
            "// linha\n".repeat(TETO_DE_LINHAS + 1),
        ),
        fonte("src/dominio/ok.rs", "// linha\n".repeat(TETO_DE_LINHAS)),
        fonte(
            "src/dominio/grande.rs",
            "// linha\n".repeat(TETO_DE_LINHAS + 2),
        ),
    ];
    let primeira = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    let segunda = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert_eq!(primeira, segunda, "a rejeição deve ser determinística");
    assert_eq!(
        primeira,
        vec![
            "src/dominio/grande.rs (302 linhas)",
            "tests/cenario/grande.rs (301 linhas)",
        ]
    );
}

#[test]
fn simulacao_de_referencia_permanece_deterministica() {
    let a = executar(&Cenario::referencia());
    let b = executar(&Cenario::referencia());
    assert_eq!(hash_hex(a.hash), "cf856b3680e44e50");
    assert_eq!(a.texto, b.texto);
    assert_eq!(a.rounds, b.rounds);
    assert_eq!(a.rounds.len(), 12);
}
