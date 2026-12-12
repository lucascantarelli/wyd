//! Ciclo de vida do processo: sobe, responde e devolve replay após reinício.
#![cfg(feature = "pg")]

use crate::comum::banco::*;

#[tokio::test]
async fn reinicio_do_processo_devolve_o_replay_gravado() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let endereco = format!("127.0.0.1:{}", porta_livre());
    let req = format!(
        "POST /accounts/{}/moderation HTTP/1.1\r\n\
         Authorization: Bearer moderator-token\r\n\
         X-Trace-Id: trace-processo\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-pg-00000014\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_BLOQUEIA.len(),
        CORPO_BLOQUEIA
    );

    let primeiro = subir(&endereco);
    let resposta = requisitar(&endereco, &req);
    assert!(resposta.starts_with("HTTP/1.1 200"));
    let original = corpo_http(&resposta);
    drop(primeiro);

    let segundo = subir(&endereco);
    let resposta = requisitar(&endereco, &req);
    assert!(resposta.starts_with("HTTP/1.1 200"));
    assert!(resposta.contains("Idempotency-Replayed: true"));
    assert_eq!(corpo_http(&resposta), original);
    drop(segundo);

    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}
