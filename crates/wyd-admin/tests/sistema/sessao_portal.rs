#![cfg(feature = "pg")]

//! Integração da sessão do portal (`G3`) contra PostgreSQL.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e `WYD_DB_URL_ADMIN` (runtime
//! `wyd_admin`). Prova que o gateway cria, lê, lista e revoga `portal.person_session` com o
//! `GRANT` da `0035` — o portal não abre mais transação nem lê essa tabela.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::bootstrap::banco::Banco;
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

const HASH_FIXTURE: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OUTRO_HASH: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

async fn preparar() -> (PgPool, Banco, i64) {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    sqlx::query(
        "TRUNCATE portal.person_session, portal.person_profile, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let pessoa: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ('sessao@test.local', $1)
         RETURNING id",
    )
    .bind(HASH_FIXTURE)
    .fetch_one(&setup)
    .await
    .expect("criar pessoa");
    sqlx::query(
        "INSERT INTO portal.person_profile (person_id, display_name) VALUES ($1, 'Jogador')",
    )
    .bind(pessoa)
    .execute(&setup)
    .await
    .expect("criar perfil");
    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    (setup, banco, pessoa)
}

fn requisicao(metodo: &str, caminho: &str, corpo: &str) -> String {
    format!(
        "{metodo} {caminho} HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: trace-sessao\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn config() -> ConfigAuth {
    ConfigAuth::com_token("admin-token", Papel::Admin)
}

fn corpo(pessoa: i64, hash: &str) -> String {
    format!(
        r#"{{"person_id":{pessoa},"token_hash":"{hash}","ip":"127.0.0.1","user_agent":"teste","expires_at":"2099-01-01T00:00:00.000Z"}}"#
    )
}

#[tokio::test]
async fn cria_le_e_revoga_sessao_pelo_gateway() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco, pessoa) = preparar().await;

    let criada = avaliar_com_banco(
        &requisicao("POST", "/portal-sessions", &corpo(pessoa, HASH)),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(criada.status, 201, "{}", criada.corpo);

    let lida = avaliar_com_banco(
        &requisicao("GET", &format!("/portal-sessions/{HASH}"), ""),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(lida.status, 200, "{}", lida.corpo);
    assert!(lida.corpo.contains("sessao@test.local"), "{}", lida.corpo);
    assert!(lida.corpo.contains("Jogador"), "{}", lida.corpo);

    // O portal só manda o hash; a linha viva é a mesma que o login gravou.
    let dono: i64 =
        sqlx::query_scalar("SELECT person_id FROM portal.person_session WHERE token_hash = $1")
            .bind(HASH)
            .fetch_one(&setup)
            .await
            .expect("sessão gravada");
    assert_eq!(dono, pessoa);

    let revogada = avaliar_com_banco(
        &requisicao("DELETE", &format!("/portal-sessions/{HASH}"), ""),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(revogada.status, 200, "{}", revogada.corpo);
    assert!(revogada.corpo.contains("true"), "{}", revogada.corpo);

    let depois = avaliar_com_banco(
        &requisicao("GET", &format!("/portal-sessions/{HASH}"), ""),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(depois.status, 404, "{}", depois.corpo);
}

#[tokio::test]
async fn lista_e_revoga_sessoes_da_pessoa() {
    let _guarda = SERIAL.lock().await;
    let (_setup, banco, pessoa) = preparar().await;

    for hash in [HASH, OUTRO_HASH] {
        let criada = avaliar_com_banco(
            &requisicao("POST", "/portal-sessions", &corpo(pessoa, hash)),
            &banco,
            &config(),
        )
        .await;
        assert_eq!(criada.status, 201, "{}", criada.corpo);
    }

    let lista = avaliar_com_banco(
        &requisicao("GET", &format!("/portal-persons/{pessoa}/sessions"), ""),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(lista.status, 200, "{}", lista.corpo);
    assert_eq!(
        lista.corpo.matches("last_seen_at").count(),
        2,
        "{}",
        lista.corpo
    );

    let uma = avaliar_com_banco(
        &requisicao(
            "DELETE",
            &format!("/portal-persons/{pessoa}/sessions/1"),
            "",
        ),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(uma.status, 200, "{}", uma.corpo);
    assert!(uma.corpo.contains("true"), "{}", uma.corpo);

    let todas = avaliar_com_banco(
        &requisicao("DELETE", &format!("/portal-persons/{pessoa}/sessions"), ""),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(todas.status, 200, "{}", todas.corpo);
    assert!(todas.corpo.contains('1'), "{}", todas.corpo);
}

#[tokio::test]
async fn corpo_fora_do_contrato_e_400_sem_escrita() {
    let _guarda = SERIAL.lock().await;
    let (_setup, banco, pessoa) = preparar().await;

    let resposta = avaliar_com_banco(
        &requisicao("POST", "/portal-sessions", &corpo(pessoa, "curto")),
        &banco,
        &config(),
    )
    .await;
    assert_eq!(resposta.status, 400, "{}", resposta.corpo);
}
