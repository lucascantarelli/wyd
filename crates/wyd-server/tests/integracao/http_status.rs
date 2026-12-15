//! Integração HTTP: rota `/serv00.htm` consome o caso de uso `PublicarStatus`.

use wyd_server::adaptador::entrada::http::saude::{avaliar, avaliar_com_metricas};
use wyd_server::infra::metricas::ServiceMetrics;

#[test]
fn serv00_retorna_corpo_de_status() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[3, 7, 12]);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "3\n7\n12\n");
}

#[test]
fn serv00_sem_virgula() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[1, 2, 3]);
    assert!(!resposta.corpo.contains(','));
}

#[test]
fn serv00_vazio() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[]);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "");
}

#[test]
fn serv00_com_metricas_conta_leitura_no_adapter_real() {
    let metricas = ServiceMetrics::new(2);
    let resposta = avaliar_com_metricas("GET /serv00.htm HTTP/1.1", true, &[3, 7, 12], &metricas);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "3\n7\n12\n");
    assert!(metricas.render().contains("wyd_status_requests_total 1"));
}
