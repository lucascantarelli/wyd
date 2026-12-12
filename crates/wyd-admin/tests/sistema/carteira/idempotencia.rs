//! Idempotência e replay da carteira contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn replay_de_carteira_nao_duplica_ledger_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let primeira = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0008",
        CORPO_AJUSTE,
    )
    .await
    .expect("primeira");
    let ResultadoAjuste::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };

    let banco_novo = Banco::conectar(&url_runtime())
        .await
        .expect("nova conexão simula reinício");
    let replay = ajustar(
        &banco_novo,
        c.conta,
        c.staff,
        "chave-carteira-0008",
        CORPO_AJUSTE,
    )
    .await
    .expect("replay");
    let ResultadoAjuste::Replay { status, corpo } = replay else {
        panic!("segunda conexão deve devolver replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0008").await,
        "completed"
    );
}

#[tokio::test]
async fn rollback_de_auditoria_desfaz_saldo_e_ledger() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0009",
        CORPO_AJUSTE,
    )
    .await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();

    assert_eq!(resultado.unwrap_err(), ErroCarteira::BancoIndisponivel);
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
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE route = '/accounts/{id}/wallet-adjustments'"
        )
        .await,
        0
    );
}

#[tokio::test]
async fn concorrencia_com_mesmo_expected_produz_um_200_e_um_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let a = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0010",
        r#"{"delta":-100,"reason":"ajuste a","expected_coin":4000}"#,
    );
    let b = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0011",
        r#"{"delta":-200,"reason":"ajuste b","expected_coin":4000}"#,
    );
    let (ra, rb) = tokio::join!(a, b);

    let mut erros = Vec::new();
    if let Err(erro) = &ra {
        erros.push(*erro);
    }
    if let Err(erro) = &rb {
        erros.push(*erro);
    }
    assert_eq!(erros, vec![ErroCarteira::EstadoDivergente]);
    assert!(matches!(
        (&ra, &rb),
        (Ok(ResultadoAjuste::Executada(_)), Err(_)) | (Err(_), Ok(ResultadoAjuste::Executada(_)))
    ));

    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert!(saldo == 3900 || saldo == 3800);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}
