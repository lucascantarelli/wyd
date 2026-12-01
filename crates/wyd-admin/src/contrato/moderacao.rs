//! Moderação de conta do `wyd-admin` (contrato C4 §4.1, RF-ADM-001).

#[cfg(test)]
mod testes {
    use crate::acoes::moderacao::RepositorioModeracao;
    use crate::auth::ConfigAuth;
    use crate::http::{avaliar_com_moderacao, EstadoModeracao};
    use crate::idempotencia::RegistroIdempotencia;

    const TOKEN_MOD: &str = "Authorization: Bearer moderator-token";

    fn requisicao(
        conta: i64,
        token: &str,
        staff: Option<i64>,
        chave: Option<&str>,
        corpo: &str,
    ) -> String {
        let mut req = format!(
            "POST /accounts/{conta}/moderation HTTP/1.1\r\n{token}\r\nX-Trace-Id: trace-1\r\n"
        );
        if let Some(staff) = staff {
            req.push_str(&format!("X-Staff-Person-Id: {staff}\r\n"));
        }
        if let Some(chave) = chave {
            req.push_str(&format!("Idempotency-Key: {chave}\r\n"));
        }
        req.push_str("\r\n");
        req.push_str(corpo);
        req
    }

    fn config() -> ConfigAuth {
        ConfigAuth::new(vec![
            ("moderator-token".into(), crate::auth::Papel::Moderator),
            ("member-token".into(), crate::auth::Papel::Member),
        ])
    }

    fn executar(
        estado: &mut (RegistroIdempotencia, RepositorioModeracao),
        req: &str,
    ) -> crate::http::Resposta {
        let mut contexto = EstadoModeracao {
            idempotencia: &mut estado.0,
            moderacao: &mut estado.1,
        };
        avaliar_com_moderacao(req, true, &config(), &mut contexto)
    }

    fn estado_com_conta(conta: i64) -> (RegistroIdempotencia, RepositorioModeracao) {
        let mut moderacao = RepositorioModeracao::novo();
        moderacao.abrir_conta(conta);
        (RegistroIdempotencia::novo(), moderacao)
    }

    #[test]
    fn bloqueia_e_confere_estado_e_auditoria() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            TOKEN_MOD,
            Some(7),
            Some("chave-de-contrato-1001"),
            r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#,
        );
        let resposta = executar(&mut estado, &req);
        assert_eq!(resposta.status, 200);
        assert!(resposta.corpo.contains(r#""blocked":true"#));

        let conta = estado.1.conta(42).unwrap();
        assert!(conta.blocked);
        assert!(conta.blocked_at.is_some());
        assert_eq!(conta.blocked_by, Some(7));
        assert_eq!(conta.reason.as_deref(), Some("multibox"));

        let auditoria = estado.1.auditoria();
        assert_eq!(auditoria.len(), 1);
        assert_eq!(auditoria[0].action, "admin.account.moderate");
        assert_eq!(auditoria[0].target, "account:42");
        assert_eq!(auditoria[0].trace_id, "trace-1");
        assert_eq!(auditoria[0].actor_person_id, 7);
        assert!(!auditoria[0].before_blocked);
        assert!(auditoria[0].after_blocked);
    }

    #[test]
    fn desbloqueia_zera_blocked_at_e_mantem_historico() {
        let mut estado = estado_com_conta(42);
        executar(
            &mut estado,
            &requisicao(
                42,
                TOKEN_MOD,
                Some(7),
                Some("chave-de-contrato-1002"),
                r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#,
            ),
        );
        let resposta = executar(
            &mut estado,
            &requisicao(
                42,
                TOKEN_MOD,
                Some(7),
                Some("chave-de-contrato-1003"),
                r#"{"blocked":false,"expected_blocked":true}"#,
            ),
        );
        assert_eq!(resposta.status, 200);
        assert!(resposta.corpo.contains(r#""blocked":false"#));
        assert!(resposta.corpo.contains(r#""blocked_at":null"#));

        let conta = estado.1.conta(42).unwrap();
        assert!(!conta.blocked);
        assert!(conta.blocked_at.is_none());
        assert_eq!(conta.blocked_by, Some(7));
        assert_eq!(conta.reason.as_deref(), Some("multibox"));
        assert_eq!(estado.1.auditoria().len(), 2);
    }

    #[test]
    fn estado_divergente_e_409_sem_escrita() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            TOKEN_MOD,
            Some(7),
            Some("chave-de-contrato-1004"),
            r#"{"blocked":true,"reason":"x","expected_blocked":true}"#,
        );
        let resposta = executar(&mut estado, &req);
        assert_eq!(resposta.status, 409);
        assert!(resposta.corpo.contains("ADM_STATE_MISMATCH"));
        assert!(!estado.1.conta(42).unwrap().blocked);
        assert!(estado.1.auditoria().is_empty());
    }

    #[test]
    fn motivo_vazio_e_422() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            TOKEN_MOD,
            Some(7),
            Some("chave-de-contrato-1005"),
            r#"{"blocked":true,"reason":"","expected_blocked":false}"#,
        );
        let resposta = executar(&mut estado, &req);
        assert_eq!(resposta.status, 422);
        assert!(resposta.corpo.contains("ADM_RULE_VIOLATION"));
        assert!(estado.1.auditoria().is_empty());
    }

    #[test]
    fn conta_inexistente_e_404() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            99,
            TOKEN_MOD,
            Some(7),
            Some("chave-de-contrato-1006"),
            r#"{"blocked":true,"reason":"x","expected_blocked":false}"#,
        );
        assert_eq!(executar(&mut estado, &req).status, 404);
    }

    #[test]
    fn member_e_403() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            "Authorization: Bearer member-token",
            Some(7),
            Some("chave-de-contrato-1007"),
            r#"{"blocked":true,"reason":"x","expected_blocked":false}"#,
        );
        assert_eq!(executar(&mut estado, &req).status, 403);
    }

    #[test]
    fn sem_staff_e_400() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            TOKEN_MOD,
            None,
            Some("chave-de-contrato-1008"),
            r#"{"blocked":true,"reason":"x","expected_blocked":false}"#,
        );
        let resposta = executar(&mut estado, &req);
        assert_eq!(resposta.status, 400);
        assert!(resposta.corpo.contains("ADM_INVALID_HEADER"));
    }

    #[test]
    fn sem_idempotency_e_428() {
        let mut estado = estado_com_conta(42);
        let req = requisicao(
            42,
            TOKEN_MOD,
            Some(7),
            None,
            r#"{"blocked":true,"reason":"x","expected_blocked":false}"#,
        );
        let resposta = executar(&mut estado, &req);
        assert_eq!(resposta.status, 428);
        assert!(resposta.corpo.contains("ADM_IDEMPOTENCY_REQUIRED"));
    }

    #[test]
    fn replay_devolve_o_mesmo_corpo_sem_segunda_auditoria() {
        let mut estado = estado_com_conta(42);
        let corpo = r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#;
        let req = requisicao(
            42,
            TOKEN_MOD,
            Some(7),
            Some("chave-de-contrato-1009"),
            corpo,
        );
        let primeira = executar(&mut estado, &req);
        let segunda = executar(&mut estado, &req);
        assert_eq!(primeira.status, 200);
        assert_eq!(segunda.status, 200);
        assert_eq!(primeira.corpo, segunda.corpo);
        assert_eq!(estado.1.auditoria().len(), 1);
    }

    #[test]
    fn mesma_chave_com_corpo_diferente_e_409() {
        let mut estado = estado_com_conta(42);
        executar(
            &mut estado,
            &requisicao(
                42,
                TOKEN_MOD,
                Some(7),
                Some("chave-de-contrato-1010"),
                r#"{"blocked":true,"reason":"x","expected_blocked":false}"#,
            ),
        );
        let resposta = executar(
            &mut estado,
            &requisicao(
                42,
                TOKEN_MOD,
                Some(7),
                Some("chave-de-contrato-1010"),
                r#"{"blocked":true,"reason":"y","expected_blocked":false}"#,
            ),
        );
        assert_eq!(resposta.status, 409);
        assert!(resposta.corpo.contains("ADM_IDEMPOTENCY_KEY_REUSED"));
        assert_eq!(estado.1.auditoria().len(), 1);
    }
}
