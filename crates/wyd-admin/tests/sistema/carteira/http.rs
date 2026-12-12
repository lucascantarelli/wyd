//! Envelope HTTP da carteira contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn http_exige_admin_e_devolve_replay_da_carteira() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "POST /accounts/{}/wallet-adjustments HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-carteira-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-carteira-0012\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_AJUSTE.len(),
        CORPO_AJUSTE
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let segundo = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(segundo.status, 200);
    assert_eq!(
        segundo
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );

    let req_moderador = req
        .replace("chave-carteira-0012", "chave-carteira-0013")
        .replace("Bearer admin-token", "Bearer moderator-token");
    let config_moderador = ConfigAuth::com_token("moderator-token", Papel::Moderator);
    let negado = avaliar_com_banco(&req_moderador, &c.banco, &config_moderador).await;
    assert_eq!(negado.status, 403);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
}

#[tokio::test]
async fn http_corpo_invalido_e_400_sem_idempotencia() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let corpo = r#"{"delta":10,"reason":"x"}"#;
    let req = format!(
        "POST /accounts/{}/wallet-adjustments HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-carteira-invalida\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-carteira-0014\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        corpo.len(),
        corpo
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let resposta = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(resposta.status, 400);
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE route = '/accounts/{id}/wallet-adjustments'"
        )
        .await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
}
