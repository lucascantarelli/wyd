//! Envelope HTTP da moderação contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn http_devolve_replay_com_cabecalho() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "POST /accounts/{}/moderation HTTP/1.1\r\n\
         Authorization: Bearer staff-token\r\n\
         X-Trace-Id: trace-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-pg-00000013\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_BLOQUEIA.len(),
        CORPO_BLOQUEIA
    );
    let config = ConfigAuth::com_token("staff-token", Papel::Moderator);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let segunda = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(segunda.status, 200);
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}
