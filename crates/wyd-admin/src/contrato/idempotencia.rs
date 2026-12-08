//! Idempotência e consulta de ação do `wyd-admin` (contrato C4).

#[cfg(test)]
mod testes {
    use crate::auth::ConfigAuth;
    use crate::http::{avaliar_com_estado, EstadoMemoria};
    use crate::idempotencia::{
        mapear_erro, ContextoIdempotencia, ErroIdempotencia, Inicio, RegistroIdempotencia,
    };

    const AUTORIZADO: &str = "Authorization: Bearer admin-token\r\nX-Trace-Id: t1";

    fn ctx(chave: &str, corpo: &str) -> ContextoIdempotencia {
        ContextoIdempotencia::novo("portal", "POST", "/broadcasts", chave, corpo)
    }

    #[test]
    fn duas_chamadas_com_a_mesma_chave_executam_uma_vez() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-contrato-01", r#"{"message":"oi"}"#);

        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        registro.complete(&c, 200, r#"{"delivered_to":1}"#).unwrap();

        assert_eq!(
            registro.begin(&c),
            Ok(Inicio::Replay {
                status: 200,
                corpo: r#"{"delivered_to":1}"#.to_string()
            })
        );
    }

    #[test]
    fn corpo_diferente_mapeia_409() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-contrato-02", r#"{"message":"oi"}"#);
        registro.begin(&c).unwrap();

        let outro = ctx("chave-de-contrato-02", r#"{"message":"tchau"}"#);
        let erro = registro.begin(&outro).unwrap_err();
        assert_eq!(erro, ErroIdempotencia::CorpoDivergente);
        assert_eq!(mapear_erro(erro), (409, "ADM_IDEMPOTENCY_KEY_REUSED"));
    }

    #[test]
    fn consulta_devolve_o_corpo_gravado() {
        let config = ConfigAuth::com_token("admin-token", crate::auth::Papel::Admin);
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-contrato-03", r#"{"a":1}"#);
        registro.begin(&c).unwrap();
        registro.complete(&c, 200, r#"{"audit_id":9001}"#).unwrap();

        let requisicao = format!("GET /actions/chave-de-contrato-03 HTTP/1.1\r\n{AUTORIZADO}");
        let resposta = avaliar_com_estado(
            &requisicao,
            true,
            &config,
            EstadoMemoria::com_idempotencia(&mut registro),
        );
        assert_eq!(resposta.status, 200);
        assert_eq!(resposta.corpo, r#"{"audit_id":9001}"#);
    }

    #[test]
    fn consulta_de_chave_inexistente_e_404() {
        let config = ConfigAuth::com_token("admin-token", crate::auth::Papel::Admin);
        let mut registro = RegistroIdempotencia::novo();
        let requisicao = format!("GET /actions/chave-de-contrato-04 HTTP/1.1\r\n{AUTORIZADO}");
        let resposta = avaliar_com_estado(
            &requisicao,
            true,
            &config,
            EstadoMemoria::com_idempotencia(&mut registro),
        );
        assert_eq!(resposta.status, 404);
    }

    #[test]
    fn consulta_de_chave_malformada_e_400() {
        let config = ConfigAuth::com_token("admin-token", crate::auth::Papel::Admin);
        let mut registro = RegistroIdempotencia::novo();
        let requisicao = format!("GET /actions/curta HTTP/1.1\r\n{AUTORIZADO}");
        let resposta = avaliar_com_estado(
            &requisicao,
            true,
            &config,
            EstadoMemoria::com_idempotencia(&mut registro),
        );
        assert_eq!(resposta.status, 400);
        assert_eq!(resposta.corpo, r#"{"erro":"ADM_INVALID_HEADER"}"#);
    }
}
