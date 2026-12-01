//! Autenticação de serviço do `wyd-admin` (contrato C4).

#[cfg(test)]
mod testes {
    use crate::auth::{ConfigAuth, ErroAuth, Papel};
    use crate::http::avaliar;

    #[test]
    fn auth_401_sem_token() {
        assert_eq!(avaliar("GET /acoes HTTP/1.1", true).status, 401);
    }

    #[test]
    fn auth_403_member() {
        let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer member-token\r\nX-Trace-Id: t1";
        assert_eq!(avaliar(req, true).status, 403);
    }

    #[test]
    fn auth_400_sem_trace() {
        let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token";
        assert_eq!(avaliar(req, true).status, 400);
    }

    #[test]
    fn auth_rotacao_dois_tokens() {
        let req1 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1";
        let req2 =
            "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token-next\r\nX-Trace-Id: t1";
        assert_eq!(avaliar(req1, true).status, 404);
        assert_eq!(avaliar(req2, true).status, 404);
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
}
