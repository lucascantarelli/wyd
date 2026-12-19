//! Guardas da `P5`: ausência de IO no crate e teto de 300 linhas para módulo manual.
//!
//! Os testes leem `src/` e `Cargo.toml` com `std::fs` (fora das camadas do crate) e
//! reprovam pelo caminho do módulo. A varredura de IO vale para `src/`, exceto o
//! comando gerador em `src/bin/gerar/`; o teto de 300 vale para `src/`, com
//! `src/gerado/` dispensado por serem tabelas geradas.

use std::fs;

#[path = "guardas/regras.rs"]
mod regras;

use regras::{
    carregar_src, fonte, raiz_do_crate, violacoes_de_dependencias, violacoes_de_io,
    violacoes_de_teto, TETO_DE_LINHAS,
};

#[test]
fn fonte_do_protocolo_nao_faz_io_nem_usa_rede_ou_processo() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-protocol");
    assert!(
        fontes.iter().any(|fonte| fonte.caminho.contains('/')),
        "a varredura precisa descer em subpastas"
    );
    assert!(
        fontes
            .iter()
            .any(|fonte| fonte.caminho == "src/bin/gerar/main.rs"),
        "a guarda precisa enxergar o comando gerador dispensado"
    );
    let violacoes = violacoes_de_io(&fontes);
    assert!(
        violacoes.is_empty(),
        "IO ou dependência externa no caminho puro do protocolo:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_io_reprova_por_modulo_e_ignora_comentario_e_cfg_test() {
    let fontes = vec![
        fonte(
            "src/payload/ruim.rs",
            "use std::fs::File;\nuse std::net::TcpStream;\nuse tokio::runtime::Runtime;\nfn x() { let _ = std::process::Command::new(\"sh\"); println!(\"oi\"); }\n// use std::fs::File;\n#[cfg(test)]\nmod testes { use std::fs; use tokio::runtime::Runtime; }\n/* use std::fs::File;\nuse std::process::Command; */\nfn depois() { let _ = std::process::Command::new(\"sh\"); }\n".to_string(),
        ),
        fonte(
            "src/payload/ok.rs",
            "use core::fmt;\nfn ok() {}\nimpl std::error::Error for Ok {}\n".to_string(),
        ),
        fonte(
            "src/payload/agrupado.rs",
            "use std::{fs, process};\n".to_string(),
        ),
        fonte(
            "src/payload/multilinha.rs",
            "use std::{\n    fs,\n    process,\n};\n".to_string(),
        ),
        fonte(
            "src/payload/cfg_multilinha.rs",
            "#[cfg( test )]\nfn teste() -> [u8; 2] {\n    let _ = tokio::runtime::Runtime::new();\n    [0; 2]\n}\nuse tokio::runtime::Runtime;\n".to_string(),
        ),
        fonte(
            "src/payload/comentario_bloco.rs",
            "/* use std::fs::File;\nuse tokio::runtime::Runtime; */\nfn ok() { let _ = \"std::fs::File\"; }\n".to_string(),
        ),
    ];
    let violacoes = violacoes_de_io(&fontes);
    for (arquivo, linha, trecho) in [
        ("src/payload/ruim.rs", 1, "std::fs"),
        ("src/payload/ruim.rs", 2, "std::net"),
        ("src/payload/ruim.rs", 3, "tokio"),
        ("src/payload/ruim.rs", 4, "std::process"),
        ("src/payload/ruim.rs", 4, "println!"),
        ("src/payload/ruim.rs", 10, "std::process"),
        ("src/payload/agrupado.rs", 1, "std::fs"),
        ("src/payload/agrupado.rs", 1, "std::process"),
        ("src/payload/multilinha.rs", 1, "std::fs"),
        ("src/payload/multilinha.rs", 1, "std::process"),
        ("src/payload/cfg_multilinha.rs", 6, "tokio"),
    ] {
        let prefixo = format!("{arquivo}:{linha} ");
        assert!(
            violacoes
                .iter()
                .any(|violacao| violacao.starts_with(&prefixo) && violacao.contains(trecho)),
            "faltou violação em {prefixo} com `{trecho}`: {violacoes:?}"
        );
    }
    assert!(
        violacoes
            .iter()
            .all(|violacao| !violacao.contains("src/payload/ok.rs")),
        "o caminho válido não pode reprovar: {violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .all(|violacao| !violacao.contains("src/payload/ruim.rs:5 ")
                && !violacao.contains("src/payload/ruim.rs:6 ")
                && !violacao.contains("src/payload/ruim.rs:7 ")
                && !violacao.contains("src/payload/ruim.rs:8 ")
                && !violacao.contains("src/payload/ruim.rs:9 ")),
        "comentário e cfg(test) não entram na guarda: {violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .all(|violacao| !violacao.contains("src/payload/comentario_bloco.rs")),
        "comentário de bloco e string não entram na guarda: {violacoes:?}"
    );
    assert!(
        violacoes.iter().all(|violacao| {
            !violacao.contains("src/payload/cfg_multilinha.rs:1 ")
                && !violacao.contains("src/payload/cfg_multilinha.rs:2 ")
                && !violacao.contains("src/payload/cfg_multilinha.rs:3 ")
                && !violacao.contains("src/payload/cfg_multilinha.rs:4 ")
                && !violacao.contains("src/payload/cfg_multilinha.rs:5 ")
        }),
        "o item cfg(test) inteiro fica fora da guarda: {violacoes:?}"
    );
}

#[test]
fn guarda_de_pureza_dispensa_apenas_o_comando_gerador() {
    let fontes = vec![
        fonte(
            "src/bin/gerar/main.rs",
            "use std::fs;\nuse std::process::ExitCode;\nfn main() { println!(\"ok\"); let _ = std::fs::read_to_string(\"x\"); }\n".to_string(),
        ),
        fonte("src/bin/outro.rs", "use std::fs;\n".to_string()),
        fonte("src/dominio/ruim.rs", "use std::fs;\n".to_string()),
    ];
    let violacoes = violacoes_de_io(&fontes);
    assert!(
        violacoes
            .iter()
            .all(|violacao| !violacao.contains("src/bin/gerar/main.rs")),
        "o comando gerador é a única dispensa de IO: {violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|violacao| violacao.contains("src/bin/outro.rs")),
        "o caminho fora da dispensa continua reprovando: {violacoes:?}"
    );
    assert!(
        violacoes
            .iter()
            .any(|violacao| violacao.contains("src/dominio/ruim.rs")),
        "a biblioteca continua pura: {violacoes:?}"
    );
}

#[test]
fn modulo_de_erro_usa_nome_em_portugues() {
    let raiz = raiz_do_crate();
    assert!(
        raiz.join("src/erro.rs").is_file(),
        "o módulo de erro deve morar em src/erro.rs"
    );
    assert!(
        !raiz.join("src/error.rs").exists(),
        "src/error.rs não deve voltar após o rename para erro.rs"
    );
    let lib = fs::read_to_string(raiz.join("src/lib.rs")).expect("lê lib.rs");
    assert!(
        lib.contains("pub mod erro;"),
        "lib.rs deve declarar o módulo erro"
    );
    assert!(
        lib.contains("pub use erro::{ErrorClass, ProtocolError};"),
        "lib.rs deve reexportar ErrorClass e ProtocolError pelo módulo erro"
    );
    assert!(
        !lib.contains("pub mod error;") && !lib.contains("pub use error::"),
        "lib.rs não pode manter a declaração ou reexportação de error"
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
        !manifesto.contains("[dependencies]"),
        "o crate puro não deve ter seção de dependências de produção"
    );
}

#[test]
fn guarda_de_dependencia_reprova_dependencia_de_producao() {
    let sintetico = "[dependencies]\ntokio = \"1\"\n\n[dev-dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dependencies]\nrand = \"0.8\"\n\n[target.'cfg(unix)'.build-dependencies]\ncc = \"1\"\n";
    let violacoes = violacoes_de_dependencias(sintetico);
    assert_eq!(
        violacoes,
        vec![
            "Cargo.toml:2 declara dependência de produção `tokio`",
            "Cargo.toml:8 declara dependência de produção `rand`",
            "Cargo.toml:11 declara dependência de produção `cc`",
        ]
    );
    assert!(
        violacoes_de_dependencias("[dev-dependencies]\nserde_json = \"1\"\n").is_empty(),
        "dev-dependencies não entram no caminho puro do protocolo"
    );
}

#[test]
fn nenhum_modulo_manual_passou_de_300_linhas() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-protocol");
    assert!(
        fontes
            .iter()
            .any(|fonte| fonte.caminho == "src/gerado/opcodes.rs"),
        "a guarda precisa enxergar a tabela gerada dispensada"
    );
    let acima = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert!(
        acima.is_empty(),
        "módulos manuais acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );
}

#[test]
fn guarda_de_teto_reprova_por_nome_e_dispensa_gerado() {
    let fontes = vec![
        fonte("src/dominio/ok.rs", "// linha\n".repeat(TETO_DE_LINHAS)),
        fonte(
            "src/dominio/grande.rs",
            "// linha\n".repeat(TETO_DE_LINHAS + 1),
        ),
        fonte(
            "src/dominio/grande2.rs",
            "// linha\n".repeat(TETO_DE_LINHAS + 2),
        ),
        fonte("src/gerado/opcodes.rs", "// tabela gerada\n".repeat(1_488)),
        fonte(
            "src/gerado/palavras.rs",
            "// tabela gerada\n".repeat(TETO_DE_LINHAS + 1),
        ),
    ];
    let primeira = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    let segunda = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert_eq!(primeira, segunda, "a rejeição deve ser determinística");
    assert_eq!(
        primeira,
        vec![
            "src/dominio/grande.rs (301 linhas)",
            "src/dominio/grande2.rs (302 linhas)",
        ]
    );
}
