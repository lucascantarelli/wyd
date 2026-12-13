use wyd_admin::adaptadores::entrada::http::autenticacao::{ConfigAuth, ErroAuth};
use wyd_admin::adaptadores::entrada::http::despacho::{avaliar_com_estado, EstadoMemoria};
use wyd_admin::dominio::papel::Papel;

fn avaliar(
    req: &str,
    config: &ConfigAuth,
) -> wyd_admin::adaptadores::entrada::http::resposta::Resposta {
    avaliar_com_estado(req, true, config, EstadoMemoria::sondas())
}

fn admin() -> ConfigAuth {
    ConfigAuth::com_token("fixture-admin", Papel::Admin)
}

fn member() -> ConfigAuth {
    ConfigAuth::com_token("fixture-member", Papel::Member)
}

fn rotacao() -> ConfigAuth {
    ConfigAuth::new(vec![
        ("fixture-admin".into(), Papel::Admin),
        ("fixture-admin-next".into(), Papel::Admin),
    ])
}

#[test]
fn auth_401_sem_token() {
    assert_eq!(
        avaliar("GET /acoes HTTP/1.1", &ConfigAuth::default()).status,
        401
    );
}

#[test]
fn auth_403_member() {
    let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer fixture-member\r\nX-Trace-Id: t1";
    assert_eq!(avaliar(req, &member()).status, 403);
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
    assert_eq!(avaliar(req1, &rotacao()).status, 404);
    assert_eq!(avaliar(req2, &rotacao()).status, 404);
}

#[test]
fn auth_config_verificar() {
    let cfg = ConfigAuth::new(vec![
        ("a".into(), Papel::Admin),
        ("m".into(), Papel::Member),
    ]);
    assert!(cfg.verificar(Some("Bearer a")).is_ok());
    assert_eq!(
        cfg.verificar(Some("Bearer m")),
        Err(ErroAuth::PapelInsuficiente)
    );
    assert_eq!(
        cfg.verificar(Some("Bearer x")),
        Err(ErroAuth::TokenInvalido)
    );
    assert_eq!(cfg.verificar(None), Err(ErroAuth::SemToken));
}
