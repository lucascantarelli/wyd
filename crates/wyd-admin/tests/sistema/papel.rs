//! Assunto `papel` — `401`/`403` no processo real e o `GRANT` do papel `wyd_admin`.
//!
//! `LAC-ADM-01` fechou no `wyd-db`: `wyd_admin` tem `USAGE` em `game`/`ops` e os `GRANT`s de
//! `0032_admin_grants.sql`, mas **não** tem `DELETE` em `game.account_moderation`. O processo
//! conecta com esse papel, recusa subir com outro `current_user` e a borda HTTP devolve o
//! envelope `ADM_*` antes de tocar o banco.
//!
//! A feature `pg` vale para o alvo todo: sem ela este arquivo nem é compilado.

#![cfg(feature = "pg")]

use crate::comum::banco::*;

fn requisicao_http(metodo: &str, caminho: &str, autorizacao: Option<&str>) -> String {
    let mut req =
        format!("{metodo} {caminho} HTTP/1.1\r\nX-Trace-Id: trace-papel\r\nConnection: close\r\n");
    if let Some(token) = autorizacao {
        req.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    req.push_str("\r\n");
    req
}

#[tokio::test]
async fn processo_recusa_401_sem_token() {
    let _serial = SERIAL.lock().await;
    let _c = preparar().await;
    let endereco = format!("127.0.0.1:{}", porta_livre());
    let processo = subir(&endereco);

    let resposta = requisitar(&endereco, &requisicao_http("GET", "/actions/chave-x", None));
    assert!(resposta.starts_with("HTTP/1.1 401"), "{resposta}");
    let corpo = corpo_http(&resposta);
    assert_eq!(corpo["error"]["code"], "ADM_UNAUTHORIZED");
    assert_eq!(corpo["error"]["trace_id"], "trace-papel");
    drop(processo);
}

#[tokio::test]
async fn processo_recusa_403_para_member() {
    let _serial = SERIAL.lock().await;
    let _c = preparar().await;
    let endereco = format!("127.0.0.1:{}", porta_livre());
    let processo = subir(&endereco);

    let resposta = requisitar(
        &endereco,
        &requisicao_http("GET", "/actions/chave-x", Some("member-token")),
    );
    assert!(resposta.starts_with("HTTP/1.1 403"), "{resposta}");
    let corpo = corpo_http(&resposta);
    assert_eq!(corpo["error"]["code"], "ADM_FORBIDDEN");
    drop(processo);
}

#[tokio::test]
async fn papel_wyd_admin_nao_apaga_moderacao() {
    let _serial = SERIAL.lock().await;
    let _c = preparar().await;
    let pool = PgPool::connect(&url_runtime())
        .await
        .expect("conectar como wyd_admin");

    let atual: String = sqlx::query_scalar("SELECT current_user")
        .fetch_one(&pool)
        .await
        .expect("current_user");
    assert_eq!(atual, "wyd_admin");

    let erro = sqlx::query("DELETE FROM game.account_moderation")
        .execute(&pool)
        .await
        .expect_err("wyd_admin não tem DELETE em moderação");
    let codigo = erro
        .as_database_error()
        .and_then(|erro| erro.code())
        .map(|codigo| codigo.into_owned());
    assert_eq!(codigo.as_deref(), Some("42501"), "{erro}");
}
