//! Testes do despacho por rota.

use super::{avaliar_com_estado, ConfigAuth, EstadoMemoria, Papel};

fn admin() -> ConfigAuth {
    ConfigAuth::com_token("fixture-admin", Papel::Admin)
}

fn avaliar(req: &str, config: &ConfigAuth) -> super::Resposta {
    avaliar_com_estado(req, true, config, EstadoMemoria::sondas())
}

#[test]
fn health_responde_200() {
    assert_eq!(
        avaliar("GET /health HTTP/1.1", &ConfigAuth::default()).status,
        200
    );
}

#[test]
fn ready_depende_do_estado() {
    assert_eq!(
        avaliar("GET /ready HTTP/1.1", &ConfigAuth::default()).status,
        200
    );
    assert_eq!(
        avaliar_com_estado(
            "GET /ready HTTP/1.1",
            false,
            &ConfigAuth::default(),
            EstadoMemoria::sondas(),
        )
        .status,
        503
    );
}

#[test]
fn status_ok_reconhece_somente_200() {
    assert!(crate::adaptadores::entrada::http::status_ok(
        "HTTP/1.1 200 OK\r\n"
    ));
    assert!(!crate::adaptadores::entrada::http::status_ok(
        "HTTP/1.1 503 Service Unavailable\r\n"
    ));
    assert!(!crate::adaptadores::entrada::http::status_ok(""));
}

#[test]
fn rota_desconhecida_e_metodo_invalido() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-admin\r\nX-Trace-Id: t1";
    assert_eq!(avaliar(req, &admin()).status, 404);
    assert_eq!(
        avaliar("DELETE /health HTTP/1.1", &ConfigAuth::default()).status,
        405
    );
}

#[test]
fn auth_401_sem_token() {
    let req = "GET /acoes HTTP/1.1";
    assert_eq!(avaliar(req, &ConfigAuth::default()).status, 401);
}

#[test]
fn auth_403_member() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-member\r\nX-Trace-Id: t1";
    assert_eq!(
        avaliar(req, &ConfigAuth::com_token("fixture-member", Papel::Member)).status,
        403
    );
}

#[test]
fn auth_400_sem_trace() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-admin";
    assert_eq!(avaliar(req, &admin()).status, 400);
}

#[test]
fn auth_rotacao_dois_tokens() {
    let req1 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-admin\r\nX-Trace-Id: t1";
    let req2 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-admin-next\r\nX-Trace-Id: t1";
    let config = ConfigAuth::new(vec![
        ("fixture-admin".into(), Papel::Admin),
        ("fixture-admin-next".into(), Papel::Admin),
    ]);
    assert_eq!(avaliar(req1, &config).status, 404);
    assert_eq!(avaliar(req2, &config).status, 404);
}

#[test]
fn repetida_depende_do_cabecalho() {
    assert!(!super::Resposta::nova(200, "{}").repetida());
    assert!(super::Resposta::nova(200, "{}")
        .com_cabecalho("Idempotency-Replayed", "true")
        .repetida());
    assert!(!super::Resposta::nova(200, "{}")
        .com_cabecalho("Idempotency-Replayed", "false")
        .repetida());
}

#[test]
fn para_wire_inclui_cabecalhos_extras() {
    let resposta = super::Resposta::nova(409, "{\"erro\":\"x\"}").com_cabecalho("Retry-After", "1");
    let wire = resposta.para_wire();
    assert!(wire.contains("HTTP/1.1 409 Conflict\r\n"));
    assert!(wire.contains("Retry-After: 1\r\n"));
    assert!(wire.contains("Content-Length: 12\r\n"));
}
