//! Escrita da moderação contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn bloqueia_desbloqueia_e_audita_na_mesma_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let resposta = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000001",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("bloquear");
    let ResultadoModeracao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert!(resposta.blocked);
    assert!(resposta.blocked_at.is_some());
    assert_eq!(resposta.audit_id, 1);

    let (blocked, reason, autor): (bool, String, Option<i64>) = sqlx::query_as(
        "SELECT blocked, reason, blocked_by FROM game.account_moderation WHERE account_id = $1",
    )
    .bind(c.conta)
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert!(blocked);
    assert_eq!(reason, "multibox");
    assert_eq!(autor, Some(c.staff));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    let (audit_id, action, target): (i64, String, String) =
        sqlx::query_as("SELECT id, action, target FROM ops.audit_log ORDER BY id LIMIT 1")
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(audit_id, resposta.audit_id as i64);
    assert_eq!(action, "admin.account.moderate");
    assert_eq!(target, format!("account:{}", c.conta));

    let resposta = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000002",
        CORPO_DESBLOQUEIA,
    )
    .await
    .expect("desbloquear");
    let ResultadoModeracao::Executada(resposta) = resposta else {
        panic!("desbloqueio deve executar");
    };
    assert!(!resposta.blocked);
    assert_eq!(resposta.blocked_at, None);

    let (blocked, blocked_at, autor, reason): (bool, Option<String>, Option<i64>, String) =
        sqlx::query_as(
            "SELECT blocked,
                    to_char(blocked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                    blocked_by, reason
               FROM game.account_moderation WHERE account_id = $1",
        )
        .bind(c.conta)
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert!(!blocked);
    assert_eq!(blocked_at, None);
    assert_eq!(autor, Some(c.staff));
    assert_eq!(reason, "multibox");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        2
    );
}

#[tokio::test]
async fn estado_divergente_nao_grava_moderacao_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000003",
        r#"{"blocked":true,"reason":"x","expected_blocked":true}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::EstadoDivergente);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-pg-00000003").await,
        "failed"
    );
}

#[tokio::test]
async fn conta_inexistente_e_404_pela_fk() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        999_999,
        c.staff,
        "chave-pg-00000004",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::ContaNaoEncontrada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-pg-00000004").await,
        "failed"
    );
}

#[tokio::test]
async fn conta_inexistente_com_expected_true_tambem_e_404() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        999_999,
        c.staff,
        "chave-pg-00000005",
        r#"{"blocked":true,"reason":"x","expected_blocked":true}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::ContaNaoEncontrada);
}

#[tokio::test]
async fn falha_de_auditoria_desfaz_a_moderacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000009",
        CORPO_BLOQUEIA,
    )
    .await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    assert_eq!(resultado.unwrap_err(), ErroModeracao::BancoIndisponivel);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE key = 'chave-pg-00000009'"
        )
        .await,
        0
    );
}

#[tokio::test]
async fn privilegio_negado_e_papel_sao_conferidos() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    assert!(c.banco.pronto().await);

    let erro = sqlx::query("DELETE FROM game.account_moderation")
        .execute(c.banco.pool().inner())
        .await
        .unwrap_err();
    let db = erro.as_database_error().expect("erro do banco");
    assert_eq!(db.code().as_deref(), Some("42501"));

    // O papel do superusuário é o do DSN de setup, não um nome fixo: o container do compose usa
    // `POSTGRES_USER` e o service container do CI usa `postgres`.
    let superusuario = url_setup()
        .rsplit_once("://")
        .and_then(|(_, resto)| resto.split_once(':'))
        .map(|(usuario, _)| usuario.to_string())
        .expect("usuario no WYD_ADMIN_TEST_URL");
    let erro = Banco::conectar(&url_setup()).await.unwrap_err();
    assert!(matches!(erro, ErroBanco::PapelInesperado(ref papel) if *papel == superusuario));
}
