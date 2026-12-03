//! Contrato da stack de observabilidade.
//!
//! Toda métrica citada nas regras precisa existir em `metrics::ServiceMetrics`;
//! todo alvo do job `wyd-server` precisa ser um dos dois processos do Compose;
//! e o Alloy precisa apontar para o Loki local. É o teste que impede painel
//! vazio ou alerta com nome inventado.

use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repositório")
}

fn ler(relativo: &str) -> String {
    let caminho = raiz().join(relativo);
    std::fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("não li {}: {erro}", caminho.display()))
}

#[test]
fn regras_usam_metricas_publicadas_e_alvos_do_compose() {
    let metricas = wyd_server::metrics::ServiceMetrics::new(2).render();
    for nome in [
        "wyd_server_uptime_seconds",
        "wyd_server_channels_published",
        "wyd_status_requests_total",
        "wyd_status_health_failures_total",
    ] {
        assert!(metricas.contains(nome), "métrica não publicada: {nome}");
    }

    let prometheus = ler("wyd-ops/scripts/monitoring/prometheus/prometheus.yml");
    for alvo in ["server-canal-1:9898", "server-canal-2:9899"] {
        assert!(prometheus.contains(alvo), "alvo ausente: {alvo}");
    }

    let alertas = ler("wyd-ops/scripts/monitoring/prometheus/alerts.yml");
    assert!(alertas.contains("up{job=\"wyd-server\"}"));
    assert!(alertas.contains("wyd_server_uptime_seconds"));

    let compose = ler("docker-compose.dev.yml");
    for porta in ["9898", "9899"] {
        assert!(
            compose.contains(porta),
            "porta de métricas ausente: {porta}"
        );
    }
}

#[test]
fn alloy_envia_logs_para_o_loki_local() {
    let alloy = ler("wyd-ops/scripts/monitoring/alloy/config.alloy");
    assert!(alloy.contains("http://loki:3100/loki/api/v1/push"));
    assert!(alloy.contains("loki.source.file"));
    assert!(alloy.contains("service  = \"wyd-server\""));
}
