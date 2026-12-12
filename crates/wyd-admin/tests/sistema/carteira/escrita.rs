//! Escrita da carteira contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn carteira_grava_saldo_ledger_e_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    aplica_primeiro_ajuste(&c).await;
    confere_saldo_ledger_e_auditoria(&c).await;
    aplica_segundo_ajuste(&c).await;
}

/// Primeiro ajuste (-1500): resposta com saldo, lançamento e auditoria próprios.
async fn aplica_primeiro_ajuste(c: &Cenario) {
    let resposta = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0001",
        CORPO_AJUSTE,
    )
    .await
    .expect("ajustar");
    let ResultadoAjuste::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.account_id, c.conta);
    assert_eq!(resposta.coin, 2500);
    assert_eq!(resposta.ledger_id, 1);
    assert_eq!(resposta.audit_id, 1);
}

/// Prova de persistência: carteira, ledger e `ops.audit_log` batem com a resposta.
async fn confere_saldo_ledger_e_auditoria(c: &Cenario) {
    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(saldo, 2500);

    let (delta, balance_after, reason): (i64, i64, String) = sqlx::query_as(
        "SELECT delta, balance_after, reason
           FROM game.account_ledger WHERE account_id = $1 ORDER BY id",
    )
    .bind(c.conta)
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(delta, -1500);
    assert_eq!(balance_after, 2500);
    assert_eq!(reason, "estorno manual");

    let (actor_kind, actor_id, action, target, detail): (
        String,
        Option<i64>,
        String,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT actor_kind, actor_id, action, target, detail
               FROM ops.audit_log ORDER BY id",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(actor_kind, "person");
    assert_eq!(actor_id, Some(c.staff));
    assert_eq!(action, "admin.wallet.adjust");
    assert_eq!(target, format!("account:{}", c.conta));
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["before"]["coin"], 4000);
    assert_eq!(detalhe["after"]["coin"], 2500);
    assert_eq!(detalhe["delta"], -1500);
    assert_eq!(detalhe["ledger_id"], 1);
    assert!(
        !detail.contains("estorno manual"),
        "motivo não entra na auditoria"
    );
}

/// Segundo ajuste (+500) com chave nova e as contagens finais.
async fn aplica_segundo_ajuste(c: &Cenario) {
    let resposta = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0002",
        r#"{"delta":500,"reason":"bonus","expected_coin":2500}"#,
    )
    .await
    .expect("segundo ajuste");
    let ResultadoAjuste::Executada(resposta) = resposta else {
        panic!("segunda chave deve executar");
    };
    assert_eq!(resposta.coin, 3000);
    assert_eq!(resposta.ledger_id, 2);
    assert_eq!(resposta.audit_id, 2);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        2
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        2
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0002").await,
        "completed"
    );
}

#[tokio::test]
async fn expected_divergente_nao_grava_carteira_ledger_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0003",
        r#"{"delta":-100,"reason":"estorno","expected_coin":3999}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::EstadoDivergente);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap(),
        4000
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0003").await,
        "failed"
    );
}

#[tokio::test]
async fn saldo_fora_da_faixa_e_422_sem_escrita() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0004",
        r#"{"delta":-4001,"reason":"estorno","expected_coin":4000}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );

    sqlx::query("UPDATE game.account_wallet SET coin = 2147483647 WHERE account_id = $1")
        .bind(c.conta)
        .execute(&c.setup)
        .await
        .unwrap();
    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0005",
        r#"{"delta":1,"reason":"bonus","expected_coin":2147483647}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn carteira_ausente_e_404() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
        .bind(c.conta)
        .execute(&c.setup)
        .await
        .unwrap();

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0006",
        CORPO_AJUSTE,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::CarteiraNaoEncontrada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0006").await,
        "failed"
    );
}

#[tokio::test]
async fn corpo_invalido_nao_abre_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0007",
        r#"{"delta":0,"reason":"x","expected_coin":4000}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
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
