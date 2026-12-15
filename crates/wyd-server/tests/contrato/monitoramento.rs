//! Contrato da stack de observabilidade.
//!
//! Toda métrica citada nas regras precisa existir em `infra::metricas::ServiceMetrics`;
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
    let metricas = wyd_server::infra::metricas::ServiceMetrics::new(2).render();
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

    let compose = ler("docker-compose.yml");
    for porta in ["9898", "9899"] {
        assert!(
            compose.contains(porta),
            "porta de métricas ausente: {porta}"
        );
    }
}

#[test]
fn compose_configura_dois_canais_com_contas_e_healthcheck_real() {
    let compose = ler("docker-compose.yml");
    for trecho in [
        "WYD_SERVER_CHANNEL: \"1\"",
        "WYD_SERVER_CHANNEL: \"2\"",
        "WYD_SERVER_HEALTH_BIND: 0.0.0.0:${WYD_SERVER_CANAL1_PORT:-7101}",
        "WYD_SERVER_HEALTH_BIND: 0.0.0.0:${WYD_SERVER_CANAL2_PORT:-7102}",
        "WYD_SERVER_METRICS_BIND: 0.0.0.0:${WYD_SERVER_METRICS_CANAL1_PORT:-9898}",
        "WYD_SERVER_METRICS_BIND: 0.0.0.0:${WYD_SERVER_METRICS_CANAL2_PORT:-9899}",
        "WYD_SERVER_CPSOCK_BIND: 0.0.0.0:${WYD_SERVER_LOGIN_CANAL1_PORT:-8281}",
        "WYD_SERVER_CPSOCK_BIND: 0.0.0.0:${WYD_SERVER_LOGIN_CANAL2_PORT:-8282}",
    ] {
        assert!(compose.contains(trecho), "compose sem {trecho}");
    }
    for trecho in [
        "WYD_SERVER_GAME_BIND: 0.0.0.0:7200",
        "WYD_SERVER_ACCOUNTS: ${WYD_SERVER_ACCOUNTS:-/tmp/wyd/contas.dev}",
        "WYD_SERVER_LOGIN_USER: ${WYD_SERVER_LOGIN_USER:-}",
        "WYD_SERVER_LOGIN_PASSWORD: ${WYD_SERVER_LOGIN_PASSWORD:-}",
        "WYD_SERVER_FEATURES: ${WYD_SERVER_FEATURES:-login,game,metrics,control,delivery}",
        "WYD_DB_URL_GAME: postgres://wyd_game:${POSTGRES_PASSWORD}@db:5432/${POSTGRES_DB}",
    ] {
        assert_eq!(
            compose.matches(trecho).count(),
            2,
            "compose sem {trecho} nos dois canais"
        );
    }
    assert!(
        compose.contains("db-init: { condition: service_completed_successfully }"),
        "compose sem dependência do db-init"
    );
    let override_ = ler("docker-compose.override.yml");
    for porta in [
        "WYD_SERVER_CANAL1_PORT",
        "WYD_SERVER_CANAL2_PORT",
        "WYD_SERVER_METRICS_CANAL1_PORT",
        "WYD_SERVER_METRICS_CANAL2_PORT",
        "WYD_SERVER_LOGIN_CANAL1_PORT",
        "WYD_SERVER_LOGIN_CANAL2_PORT",
    ] {
        assert!(
            override_.contains(porta),
            "override sem porta publicada: {porta}"
        );
    }
    let dockerfile = ler("wyd-ops/wyd-server.Dockerfile");
    assert!(dockerfile.contains("ENTRYPOINT [\"/usr/local/bin/wyd-server\"]"));
    assert!(dockerfile.contains("HEALTHCHECK"));
    assert!(dockerfile.contains("\"--ready\""));
    assert!(!dockerfile.contains("server-entrypoint.sh"));
}

#[test]
fn compose_liga_metricas_do_portal_e_controle_dos_dois_canais() {
    let compose = ler("docker-compose.yml");
    for trecho in [
        "WYD_OPS_METRICS_URL: http://server-canal-1:${WYD_SERVER_METRICS_CANAL1_PORT:-9898}/metrics",
        "WYD_SERVER_CONTROL_URLS: 1:1=http://server-canal-1:${WYD_SERVER_CANAL1_PORT:-7101}/internal/v1/control,1:2=http://server-canal-2:${WYD_SERVER_CANAL2_PORT:-7102}/internal/v1/control",
    ] {
        assert!(compose.contains(trecho), "compose sem {trecho}");
    }
}

#[test]
fn alloy_envia_logs_para_o_loki_local() {
    let alloy = ler("wyd-ops/scripts/monitoring/alloy/config.alloy");
    assert!(alloy.contains("http://loki:3100/loki/api/v1/push"));
    assert!(alloy.contains("loki.source.file"));
    assert!(alloy.contains("service  = \"wyd-server\""));
}
