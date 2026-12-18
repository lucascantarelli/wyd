//! Guardas da `N5`: importação entre camadas, confinamento do Tokio e teto de 300 linhas.
//!
//! Os testes leem `src/` com `std::fs` (fora das camadas do crate) e reprovam pelo caminho
//! do módulo. O teto de 300 vale para `src/` (`Q11`/`Q18`; `tests/` são fixtures e não
//! entram na contagem). Árvores sintéticas provam que a guarda falha quando uma regra é
//! violada, que comentário (linha e bloco) e `#[cfg(test)]` não contam como produção e que
//! `use` agrupado e de várias linhas é lido.

#[path = "guardas/regras.rs"]
mod regras;

use regras::{
    carregar_src, fonte, raiz_do_crate, violacoes_de_importacao, violacoes_de_teto, TETO_DE_LINHAS,
};

#[test]
fn src_respeita_fronteira_de_importacao_entre_camadas() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-net");
    assert!(!fontes.is_empty(), "esperava fontes em src/");
    assert!(
        fontes.iter().any(|fonte| fonte.caminho.contains('/')),
        "a varredura precisa descer em subpastas"
    );
    let violacoes = violacoes_de_importacao(&fontes);
    assert!(
        violacoes.is_empty(),
        "importações fora da fronteira do wyd-net:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_importacao_reprova_por_caminho_e_ignora_comentario_e_cfg_test() {
    let fontes = vec![
        fonte(
            "src/modelo/ruim.rs",
            "use std::fs::File;\nuse crate::dominio::sessao::Sessao;\n",
        ),
        fonte(
            "src/dominio/ruim.rs",
            "use tokio::runtime::Runtime;\nuse crate::adaptador::tokio::servidor::ListenerTokio;\nuse crate::porta::transporte::Transporte;\nfn x() { let _ = std::process::Command::new(\"sh\"); }\n// use tokio::runtime::Runtime;\n#[cfg(test)]\nmod testes { use crate::adaptador::Coisa; use tokio::runtime::Runtime; }\n",
        ),
        fonte(
            "src/porta/ruim.rs",
            "use tokio::runtime::Runtime;\nuse crate::adaptador::tokio::servidor::ConexaoTokio;\n",
        ),
        fonte(
            "src/aplicacao/ruim.rs",
            "use crate::adaptador::tokio::servidor::ListenerTokio;\nuse crate::observability::Metricas;\n",
        ),
        fonte(
            "src/adaptador/tokio/ruim.rs",
            "use crate::dominio::sessao::Sessao;\nuse crate::porta::transporte::Transporte;\nuse tokio::net::TcpStream;\n",
        ),
        fonte(
            "src/protocol_bridge/ruim.rs",
            "use wyd_protocol::payload::Coisa;\n",
        ),
        fonte(
            "src/aplicacao/ok.rs",
            "use crate::dominio::taxa::LimiteTaxa;\nuse crate::modelo::perfil::PerfilDeRede;\nuse crate::porta::metricas::Metricas;\nuse crate::error::{Erro, MotivoDeRecusa};\nuse std::net::IpAddr;\nuse std::time::Duration;\nuse std::sync::{Arc, Mutex};\n",
        ),
        fonte(
            "src/dominio/agrupado.rs",
            "use std::{fs, process};\nuse std::net::{TcpStream, TcpListener};\nuse std::time::{Instant, SystemTime};\nuse tokio::{runtime::Runtime};\nuse crate::{adaptador::Coisa, dominio::sessao::Sessao};\n",
        ),
        fonte(
            "src/dominio/cfg_no_meio.rs",
            "#[cfg(test)]\nmod testes { use crate::adaptador::Coisa; }\nuse tokio::runtime::Runtime;\n",
        ),
        fonte(
            "src/dominio/mod_local.rs",
            "pub(super) mod interno;\nuse interno::Coisa;\n",
        ),
        fonte(
            "src/dominio/ok_agrupado.rs",
            "use crate::{dominio::sessao::Sessao, modelo::perfil::PerfilDeRede};\nuse std::sync::{Arc, Mutex};\n",
        ),
        fonte(
            "src/dominio/comentario_bloco.rs",
            "/* use tokio::runtime::Runtime;\nuse std::fs::File; */\nuse std::process::Command;\n",
        ),
        fonte(
            "src/dominio/use_multilinha.rs",
            "use std::{\n    fs,\n    process,\n};\n",
        ),
        fonte(
            "src/dominio/cfg_multilinha.rs",
            "#[cfg( test )]\nfn teste() -> [u8; 2] {\n    let _ = tokio::runtime::Runtime::new();\n    [0; 2]\n}\nuse tokio::runtime::Runtime;\n",
        ),
        fonte(
            "src/dominio/use_visivel.rs",
            "pub(crate) use crate::dominio::taxa::LimiteTaxa;\npub use crate::adaptador::Coisa;\n",
        ),
    ];
    let violacoes = violacoes_de_importacao(&fontes);
    for (arquivo, linha, trecho) in [
        ("src/modelo/ruim.rs", 1, "std::fs"),
        ("src/modelo/ruim.rs", 2, "crate::dominio::sessao::Sessao"),
        ("src/dominio/ruim.rs", 1, "tokio"),
        ("src/dominio/ruim.rs", 2, "crate::adaptador"),
        ("src/dominio/ruim.rs", 3, "crate::porta"),
        ("src/dominio/ruim.rs", 4, "std::process"),
        ("src/porta/ruim.rs", 1, "tokio"),
        ("src/porta/ruim.rs", 2, "crate::adaptador"),
        ("src/aplicacao/ruim.rs", 1, "crate::adaptador"),
        ("src/aplicacao/ruim.rs", 2, "crate::observability"),
        ("src/adaptador/tokio/ruim.rs", 1, "crate::dominio"),
        ("src/protocol_bridge/ruim.rs", 1, "wyd_protocol"),
        ("src/dominio/agrupado.rs", 1, "std::fs"),
        ("src/dominio/agrupado.rs", 1, "std::process"),
        ("src/dominio/agrupado.rs", 2, "TcpStream"),
        ("src/dominio/agrupado.rs", 2, "TcpListener"),
        ("src/dominio/agrupado.rs", 3, "Instant"),
        ("src/dominio/agrupado.rs", 3, "SystemTime"),
        ("src/dominio/agrupado.rs", 4, "tokio"),
        ("src/dominio/agrupado.rs", 5, "crate::adaptador"),
        ("src/dominio/cfg_no_meio.rs", 3, "tokio"),
        ("src/dominio/comentario_bloco.rs", 3, "std::process"),
        ("src/dominio/use_multilinha.rs", 1, "std::fs"),
        ("src/dominio/use_multilinha.rs", 1, "std::process"),
        ("src/dominio/cfg_multilinha.rs", 6, "tokio"),
        ("src/dominio/use_visivel.rs", 2, "crate::adaptador"),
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
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("src/aplicacao/ok.rs")),
        "o caminho válido não pode reprovar: {violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("src/dominio/ruim.rs:5")
                || violacao.contains("src/dominio/ruim.rs:6")),
        "comentário e cfg(test) não entram na guarda: {violacoes:?}"
    );
    assert!(
        !violacoes.iter().any(
            |violacao| violacao.contains("src/adaptador/tokio/ruim.rs:2")
                || violacao.contains("src/adaptador/tokio/ruim.rs:3")
        ),
        "o adaptador pode importar porta e Tokio: {violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|violacao| violacao.contains("src/dominio/ruim.rs:7")),
        "o módulo de teste não entra na guarda: {violacoes:?}"
    );
    assert!(
        !violacoes.iter().any(|violacao| {
            violacao.starts_with("src/dominio/agrupado.rs:5 ")
                && violacao.contains("crate::dominio::sessao::Sessao")
        }),
        "o caminho permitido do use agrupado não pode reprovar: {violacoes:?}"
    );
    for prefixo in [
        "src/dominio/cfg_no_meio.rs:1",
        "src/dominio/cfg_no_meio.rs:2",
        "src/dominio/comentario_bloco.rs:1",
        "src/dominio/comentario_bloco.rs:2",
        "src/dominio/use_multilinha.rs:2",
        "src/dominio/use_multilinha.rs:3",
        "src/dominio/use_multilinha.rs:4",
        "src/dominio/cfg_multilinha.rs:1",
        "src/dominio/cfg_multilinha.rs:2",
        "src/dominio/cfg_multilinha.rs:3",
        "src/dominio/cfg_multilinha.rs:4",
        "src/dominio/cfg_multilinha.rs:5",
        "src/dominio/use_visivel.rs:1",
        "src/dominio/mod_local.rs",
        "src/dominio/ok_agrupado.rs",
    ] {
        assert!(
            !violacoes.iter().any(|violacao| violacao.contains(prefixo)),
            "não deveria reprovar {prefixo}: {violacoes:?}"
        );
    }
}

#[test]
fn tokio_de_producao_so_aparece_no_adaptador_tokio() {
    let sintetico = vec![
        fonte("src/aplicacao/ruim.rs", "use tokio::runtime::Runtime;\n"),
        fonte(
            "src/aplicacao/agrupado.rs",
            "use tokio::{runtime::Runtime};\n",
        ),
        fonte("src/aplicacao/raiz.rs", "use tokio;\n"),
        fonte("src/aplicacao/extern_crate.rs", "extern crate tokio;\n"),
        fonte(
            "src/aplicacao/extern_crate_pub.rs",
            "pub extern crate tokio as tk;\n",
        ),
        fonte(
            "src/aplicacao/extern_crate_serde.rs",
            "extern crate serde;\n",
        ),
        fonte(
            "src/adaptador/tokio/ok.rs",
            "use tokio::net::TcpStream;\nuse tokio::{sync::Mutex};\nextern crate tokio;\n",
        ),
    ];
    let violacoes = violacoes_de_importacao(&sintetico);
    for arquivo in [
        "src/aplicacao/ruim.rs:1",
        "src/aplicacao/agrupado.rs:1",
        "src/aplicacao/raiz.rs:1",
        "src/aplicacao/extern_crate.rs:1",
        "src/aplicacao/extern_crate_pub.rs:1",
    ] {
        assert!(
            violacoes
                .iter()
                .any(|v| v.starts_with(arquivo) && v.contains("tokio")),
            "faltou violação em {arquivo}: {violacoes:?}"
        );
    }
    assert!(
        !violacoes
            .iter()
            .any(|v| v.contains("src/adaptador/tokio/ok.rs")),
        "o adaptador Tokio é o dono do Tokio de produção: {violacoes:?}"
    );
    assert!(
        !violacoes
            .iter()
            .any(|v| v.contains("src/aplicacao/extern_crate_serde.rs")),
        "outro extern crate não é Tokio: {violacoes:?}"
    );
}

#[test]
fn src_fica_no_teto_de_300_linhas() {
    let fontes = carregar_src(raiz_do_crate()).expect("lê src do wyd-net");
    let acima = violacoes_de_teto(&fontes, TETO_DE_LINHAS);
    assert!(
        acima.is_empty(),
        "módulos acima do teto de {TETO_DE_LINHAS} linhas: {}",
        acima.join(", ")
    );
}

#[test]
fn guarda_de_teto_reprova_por_nome_com_300_aceito_e_301_reprovado() {
    let fontes = vec![
        fonte("src/dominio/ok.rs", &"// linha\n".repeat(TETO_DE_LINHAS)),
        fonte(
            "src/dominio/grande.rs",
            &"// linha\n".repeat(TETO_DE_LINHAS + 1),
        ),
        fonte(
            "src/dominio/grande2.rs",
            &"// linha\n".repeat(TETO_DE_LINHAS + 2),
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
