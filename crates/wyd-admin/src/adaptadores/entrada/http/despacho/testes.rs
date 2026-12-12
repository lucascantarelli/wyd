//! Testes do despacho por rota.

#[test]
fn health_responde_200() {
    assert_eq!(super::avaliar("GET /health HTTP/1.1", false).status, 200);
}

#[test]
fn ready_depende_do_estado() {
    assert_eq!(super::avaliar("GET /ready HTTP/1.1", true).status, 200);
    assert_eq!(super::avaliar("GET /ready HTTP/1.1", false).status, 503);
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
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1";
    assert_eq!(super::avaliar(req, true).status, 404);
    assert_eq!(super::avaliar("DELETE /health HTTP/1.1", true).status, 405);
}

#[test]
fn auth_401_sem_token() {
    let req = "GET /acoes HTTP/1.1";
    assert_eq!(super::avaliar(req, true).status, 401);
}

#[test]
fn auth_403_member() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer member-token\r\nX-Trace-Id: t1";
    assert_eq!(super::avaliar(req, true).status, 403);
}

#[test]
fn auth_400_sem_trace() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token";
    assert_eq!(super::avaliar(req, true).status, 400);
}

#[test]
fn auth_rotacao_dois_tokens() {
    let req1 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1";
    let req2 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token-next\r\nX-Trace-Id: t1";
    assert_eq!(super::avaliar(req1, true).status, 404);
    assert_eq!(super::avaliar(req2, true).status, 404);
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
