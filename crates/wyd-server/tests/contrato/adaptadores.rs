//! Contrato da árvore da R4: adaptadores, infra e bootstrap.

use std::path::{Path, PathBuf};

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn adaptador_tem_os_modulos_da_r4() {
    let raiz = src();
    for relativo in [
        "adaptador/mod.rs",
        "adaptador/entrada/mod.rs",
        "adaptador/entrada/cpsock/mod.rs",
        "adaptador/entrada/cpsock/servidor.rs",
        "adaptador/entrada/cpsock/leitura.rs",
        "adaptador/entrada/cpsock/resposta.rs",
        "adaptador/entrada/cpsock/testes.rs",
        "adaptador/entrada/http/mod.rs",
        "adaptador/entrada/http/saude.rs",
        "adaptador/entrada/http/controle.rs",
        "adaptador/entrada/http/metricas.rs",
        "adaptador/saida/mod.rs",
        "adaptador/saida/arquivo/mod.rs",
        "adaptador/saida/arquivo/contas.rs",
        "adaptador/saida/memoria/mod.rs",
        "adaptador/saida/memoria/controle.rs",
        "adaptador/saida/postgres/mod.rs",
        "adaptador/saida/postgres/entrega.rs",
        "adaptador/captura/mod.rs",
        "adaptador/captura/ecap/mod.rs",
        "adaptador/captura/ecap/config.rs",
        "adaptador/captura/ecap/tipos.rs",
        "adaptador/captura/ecap/escuta.rs",
        "adaptador/captura/ecap/sessao.rs",
        "adaptador/captura/ecap/relatorio.rs",
        "adaptador/captura/ecap/tempo.rs",
        "adaptador/captura/ecap/hash.rs",
        "adaptador/captura/ecap/wydcap/mod.rs",
        "adaptador/captura/ecap/wydcap/formato.rs",
        "adaptador/captura/ecap/wydcap/gravador.rs",
        "adaptador/captura/ecap/wydcap/leitura.rs",
        "adaptador/captura/ecap/wydcap/testes.rs",
        "adaptador/captura/peer/mod.rs",
        "infra/mod.rs",
        "infra/log.rs",
        "infra/metricas.rs",
        "bootstrap/mod.rs",
        "bootstrap/configuracao.rs",
        "bootstrap/composicao.rs",
        "porta/contas.rs",
        "bootstrap/processo.rs",
        "bootstrap/servicos.rs",
    ] {
        assert!(
            raiz.join(relativo).is_file(),
            "módulo da R4 ausente: {relativo}"
        );
    }
    for antigo in [
        "login",
        "control",
        "health",
        "metrics",
        "delivery",
        "capture",
        "peer",
        "composition",
        "observability",
    ] {
        assert!(
            !raiz.join(antigo).exists(),
            "módulo antigo ainda existe em src/: {antigo}"
        );
    }
}

#[test]
fn composicao_liga_o_wyd_core() {
    let cargo = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("lê Cargo.toml");
    assert!(
        cargo.contains("wyd-core = { path = \"../wyd-core\" }"),
        "wyd-core não declarado no Cargo.toml"
    );
    let composicao = std::fs::read_to_string(src().join("bootstrap/composicao.rs"))
        .expect("lê bootstrap/composicao.rs");
    assert!(
        composicao.contains("Simulacao::nova"),
        "bootstrap/composicao não instancia a simulação do core"
    );
}

#[test]
fn composicao_liga_o_wyd_sim() {
    let cargo = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("lê Cargo.toml");
    assert!(
        cargo.contains("wyd-sim = { path = \"../wyd-sim\" }"),
        "wyd-sim não declarado no Cargo.toml"
    );
    let mundo = std::fs::read_to_string(src().join("bootstrap/composicao/mundo.rs"))
        .expect("lê bootstrap/composicao/mundo.rs");
    assert!(
        mundo.contains("wyd_sim::movement") && mundo.contains("TERRENO_NEUTRO_BPS"),
        "MotorDoCanal não consome o deslocamento do wyd-sim"
    );
}
