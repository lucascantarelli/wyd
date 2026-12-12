//! Idempotência e replay da moderação contra PostgreSQL real.
#![cfg(feature = "pg")]

use super::*;

#[tokio::test]
async fn replay_apos_nova_conexao_devolve_o_corpo_sem_reexecutar() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let primeira = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000006",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("primeira");
    let ResultadoModeracao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };

    let banco_novo = Banco::conectar(&url_runtime())
        .await
        .expect("nova conexão simula reinício");
    let replay = executar(
        &banco_novo,
        c.conta,
        c.staff,
        "chave-pg-00000006",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("replay");
    let ResultadoModeracao::Replay { status, corpo } = replay else {
        panic!("segunda conexão deve devolver replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-pg-00000006").await,
        "completed"
    );
    let consultada = c
        .banco
        .consultar_acao("chave-pg-00000006")
        .await
        .unwrap()
        .expect("ação gravada");
    match consultada {
        EstadoAcao::Concluida { status, corpo } => {
            assert_eq!(status, 200);
            let consultado: serde_json::Value = serde_json::from_str(&corpo).unwrap();
            assert_eq!(consultado, esperado);
        }
        EstadoAcao::Falha => panic!("ação concluída, não falha"),
    }
}

#[tokio::test]
async fn mesma_chave_com_corpo_diferente_e_409_sem_reexecutar() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000007",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap();
    let erro = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000007",
        r#"{"blocked":true,"reason":"outro","expected_blocked":false}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::IdempotenciaReusada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn concorrencia_na_mesma_chave_recebe_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let chave = "chave-pg-00000008";
    let hash = hash_canonico(CORPO_BLOQUEIA);
    let setup = c.setup.clone();
    let (pronto_tx, pronto_rx) = oneshot::channel();
    let (liberar_tx, liberar_rx) = oneshot::channel();
    let detentor = tokio::spawn(async move {
        let mut tx: Transaction<'_, Postgres> = setup.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO ops.idempotency_record
                   (caller, method, route, key, body_sha256, state)
             VALUES ('portal', 'POST', $1, $2, $3, 'in_progress')",
        )
        .bind(ROTA)
        .bind(chave)
        .bind(hash)
        .execute(&mut *tx)
        .await
        .unwrap();
        pronto_tx.send(()).unwrap();
        let _ = liberar_rx.await;
        tx.rollback().await.unwrap();
    });
    pronto_rx.await.unwrap();

    let inicio = Instant::now();
    let erro = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .unwrap_err();
    assert_eq!(erro, ErroModeracao::IdempotenciaEmExecucao);
    assert!(inicio.elapsed() < Duration::from_secs(4));
    let _ = liberar_tx.send(());
    detentor.await.unwrap();

    let resposta = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .expect("após liberar, a mesma chave executa");
    assert!(matches!(resposta, ResultadoModeracao::Executada(_)));
}

#[tokio::test]
async fn paridade_entre_memoria_e_sql() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let corpo = CorpoModeracao::de_json(CORPO_BLOQUEIA).unwrap();
    let mut memoria = RepositorioModeracao::novo();
    memoria.abrir_conta(1);

    let mem = memoria
        .moderar(1, c.staff, &corpo, "trace-memoria", "2026-12-01T00:00:00Z")
        .unwrap();
    let sql = match executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000010",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap()
    {
        ResultadoModeracao::Executada(resposta) => resposta,
        ResultadoModeracao::Replay { .. } => panic!("primeira chamada não é replay"),
    };
    assert_eq!(mem.blocked, sql.blocked);
    assert_eq!(mem.blocked_at.is_some(), sql.blocked_at.is_some());
    assert_eq!(mem.audit_id, sql.audit_id);

    let corpo_desbloqueia = CorpoModeracao::de_json(CORPO_DESBLOQUEIA).unwrap();
    let mem = memoria
        .moderar(
            1,
            c.staff,
            &corpo_desbloqueia,
            "trace-memoria",
            "2026-12-01T00:00:00Z",
        )
        .unwrap();
    let sql = match executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000011",
        CORPO_DESBLOQUEIA,
    )
    .await
    .unwrap()
    {
        ResultadoModeracao::Executada(resposta) => resposta,
        ResultadoModeracao::Replay { .. } => panic!("desbloqueio executa"),
    };
    assert_eq!(mem.blocked, sql.blocked);
    assert_eq!(mem.blocked_at, sql.blocked_at);
    assert_eq!(mem.audit_id, sql.audit_id);
}

#[tokio::test]
async fn retry_de_falha_reusa_a_linha_e_executa() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let chave = "chave-pg-00000012";
    let hash = hash_canonico(CORPO_BLOQUEIA);
    sqlx::query(
        "INSERT INTO ops.idempotency_record
               (caller, method, route, key, body_sha256, state, closed_at)
         VALUES ('portal', 'POST', $1, $2, $3, 'failed', now())",
    )
    .bind(ROTA)
    .bind(chave)
    .bind(hash)
    .execute(&c.setup)
    .await
    .unwrap();
    let resposta = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .expect("retry de failed");
    assert!(matches!(resposta, ResultadoModeracao::Executada(_)));
    assert_eq!(estado_idempotencia(&c.setup, chave).await, "completed");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}
