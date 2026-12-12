#![cfg(feature = "pg")]

//! Integração do provisionamento de conta (`POST /accounts`, `RF-POR-004`) contra PostgreSQL.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e `WYD_DB_URL_ADMIN` (runtime
//! `wyd_admin`). A série de migrations é aplicada externamente pelo CI/ambiente local; o teste não
//! pula por falta de DSN.
//!
//! Prova o caminho escolhido no `ADR-POR-0002`: o portal não escreve em `game`; o `wyd-admin` grava
//! conta e carteira com saldo zero na mesma transação, com auditoria e idempotência.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::bootstrap::banco::Banco;
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

async fn preparar() -> (PgPool, Banco, i64) {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    sqlx::query(
        "TRUNCATE game.account_ledger, game.account_wallet, game.account_moderation,
                  ops.audit_log, ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let pessoa: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('conta@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar pessoa");
    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    (setup, banco, pessoa)
}

fn corpo(pessoa: i64, login: &str) -> String {
    format!(
        r#"{{"person_id":{pessoa},"login":"{login}","password_hash":"{HASH}","pin_hash":"{HASH}"}}"#
    )
}

fn requisicao(pessoa: i64, chave: &str, corpo: &str) -> String {
    format!(
        "POST /accounts HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: trace-conta\r\nX-Person-Id: {pessoa}\r\nIdempotency-Key: {chave}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn config() -> ConfigAuth {
    ConfigAuth::com_token("admin-token", Papel::Admin)
}

#[tokio::test]
async fn cria_conta_e_carteira_com_saldo_zero_e_audita() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco, pessoa) = preparar().await;

    let resposta = avaliar_com_banco(
        &requisicao(pessoa, "chave-conta-0001", &corpo(pessoa, "jogador.1")),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(resposta.status, 201, "{}", resposta.corpo);

    let linha = sqlx::query_as::<_, (i64, i16, String)>(
        "SELECT id, slot, login FROM game.account WHERE person_id = $1",
    )
    .bind(pessoa)
    .fetch_one(&setup)
    .await
    .expect("conta criada");
    assert_eq!(linha.0, 1);
    assert_eq!(linha.1, 1);
    assert_eq!(linha.2, "jogador.1");

    let coin: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(linha.0)
            .fetch_one(&setup)
            .await
            .expect("carteira criada");
    assert_eq!(coin, 0);

    let (acao, alvo): (String, String) = sqlx::query_as(
        "SELECT action, target FROM ops.audit_log WHERE action = 'admin.account.create'",
    )
    .fetch_one(&setup)
    .await
    .expect("auditoria");
    assert_eq!(acao, "admin.account.create");
    assert_eq!(alvo, format!("account:{}", linha.0));
}

#[tokio::test]
async fn replay_da_chave_nao_duplica_conta() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco, pessoa) = preparar().await;
    let pedido = requisicao(pessoa, "chave-conta-0002", &corpo(pessoa, "jogador.2"));

    let primeira = avaliar_com_banco(&pedido, &banco, &config()).await;
    assert_eq!(primeira.status, 201, "{}", primeira.corpo);

    let segunda = avaliar_com_banco(&pedido, &banco, &config()).await;
    assert_eq!(segunda.status, 201, "{}", segunda.corpo);
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome.eq_ignore_ascii_case("Idempotency-Replayed"))
            .map(|(_, valor)| valor.as_str()),
        Some("true")
    );

    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM game.account WHERE person_id = $1")
        .bind(pessoa)
        .fetch_one(&setup)
        .await
        .unwrap();
    assert_eq!(total, 1);
    let primeira_json: serde_json::Value = serde_json::from_str(&primeira.corpo).unwrap();
    let segunda_json: serde_json::Value = serde_json::from_str(&segunda.corpo).unwrap();
    assert_eq!(segunda_json, primeira_json);
}

#[tokio::test]
async fn sexta_conta_e_409_e_login_repetido_e_409() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco, pessoa) = preparar().await;

    for vaga in 1..=5 {
        let chave = format!("chave-conta-vaga-{vaga}");
        let login = format!("jogador{vaga}");
        let resposta = avaliar_com_banco(
            &requisicao(pessoa, &chave, &corpo(pessoa, &login)),
            &banco,
            &config(),
        )
        .await;
        assert_eq!(resposta.status, 201, "vaga {vaga}: {}", resposta.corpo);
    }

    let sexta = avaliar_com_banco(
        &requisicao(pessoa, "chave-conta-vaga-6", &corpo(pessoa, "jogador6")),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(sexta.status, 409, "{}", sexta.corpo);
    assert!(sexta.corpo.contains("ADM_ACCOUNT_LIMIT"), "{}", sexta.corpo);

    let outra: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('outra@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar segunda pessoa");
    let repetido = avaliar_com_banco(
        &requisicao(outra, "chave-conta-login", &corpo(outra, "jogador1")),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(repetido.status, 409, "{}", repetido.corpo);
    assert!(
        repetido.corpo.contains("ADM_LOGIN_TAKEN"),
        "{}",
        repetido.corpo
    );
}

#[tokio::test]
async fn portal_continua_sem_escrita_em_game() {
    let _guarda = SERIAL.lock().await;
    let (setup, _banco, pessoa) = preparar().await;

    // A fronteira do `ADR-POR-0002` é medida no banco, não na leitura do código.
    let mut tx = setup.begin().await.expect("abrir transação");
    sqlx::query("SET LOCAL ROLE wyd_portal")
        .execute(&mut *tx)
        .await
        .expect("assumir papel do portal");
    let erro = sqlx::query(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'direto', $2)",
    )
    .bind(pessoa)
    .bind(HASH)
    .execute(&mut *tx)
    .await
    .expect_err("o portal não alcança game");
    let codigo = erro
        .as_database_error()
        .and_then(|erro| erro.code())
        .map(|codigo| codigo.into_owned());
    assert_eq!(codigo.as_deref(), Some("42501"), "{erro}");
    let _ = tx.rollback().await;
}

#[tokio::test]
async fn pessoa_do_cabecalho_precisa_bater_com_o_corpo() {
    let _guarda = SERIAL.lock().await;
    let (_setup, banco, pessoa) = preparar().await;

    let resposta = avaliar_com_banco(
        &requisicao(pessoa, "chave-conta-header", &corpo(pessoa + 1, "outro")),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(resposta.status, 400, "{}", resposta.corpo);
    assert!(
        resposta.corpo.contains("ADM_INVALID_HEADER"),
        "{}",
        resposta.corpo
    );
}
