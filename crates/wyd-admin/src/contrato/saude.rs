//! Sondas de saúde do `wyd-admin` (contrato C4).

/// Verifica que `/health` responde a forma exata do C4 e `/ready` responde 503
/// quando o banco está indisponível.
#[cfg(test)]
mod testes {
    use crate::http::avaliar;

    #[test]
    fn saude() {
        // /health sempre responde 200
        assert_eq!(avaliar("GET /health HTTP/1.1", false).status, 200);
        // /ready com banco parado (pronto=false) devolve 503
        let resposta = avaliar("GET /ready HTTP/1.1", false);
        assert_eq!(resposta.status, 503);
        assert!(resposta.corpo.contains("ADM_DB_UNAVAILABLE"));
    }

    #[test]
    fn health_tem_a_forma_do_c4() {
        let resposta = avaliar("GET /health HTTP/1.1", false);

        assert_eq!(resposta.status, 200);
        assert_eq!(resposta.corpo, r#"{"status":"ok"}"#);

        let wire = resposta.para_wire();
        assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(wire.contains("Content-Type: application/json; charset=utf-8\r\n"));
        assert!(wire.ends_with(r#"{"status":"ok"}"#));
    }
}
