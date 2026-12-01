//! Sondas de saúde do `wyd-admin` (contrato C4).

use crate::http::avaliar;

/// Verifica que `/health` responde 200 e `/ready` responde 503 quando o banco está indisponível.
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn saude() {
        // /health sempre responde 200
        assert_eq!(avaliar("GET /health HTTP/1.1", false).status, 200);
        // /ready com banco parado (pronto=false) devolve 503
        let resposta = avaliar("GET /ready HTTP/1.1", false);
        assert_eq!(resposta.status, 503);
        assert!(resposta.corpo.contains("ADM_DB_UNAVAILABLE"));
    }
}
