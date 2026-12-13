//! Harness dos testes de sistema: pool, cenário, contagem e processo.
//!
//! Exige a feature `pg` e os DSNs `WYD_ADMIN_TEST_URL` (superusuário) e
//! `WYD_DB_URL_ADMIN` (runtime no papel `wyd_admin`). Os reexports evitam que
//! cada assunto repita a lista de imports.
#![cfg(feature = "pg")]

pub use serde_json;
pub use sqlx;
pub use sqlx::postgres::PgPoolOptions;
pub use sqlx::{PgPool, Postgres, Transaction};
pub use std::net::TcpListener;
pub use std::process::{Child, Command, Stdio};
pub use std::time::{Duration, Instant};
pub use tokio::sync::{oneshot, Mutex};
pub use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
pub use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
pub use wyd_admin::bootstrap::banco::{
    Banco, ErroBanco, EstadoAcao, PedidoAjuste, PedidoModeracao, ResultadoAjuste,
    ResultadoModeracao,
};
pub use wyd_admin::dominio::carteira::ajuste::CorpoAjuste;
pub use wyd_admin::dominio::idempotencia::resumo::hash_canonico;
pub use wyd_admin::dominio::moderacao::acao::CorpoModeracao;
pub use wyd_admin::dominio::moderacao::estado::RepositorioModeracao;
pub use wyd_admin::dominio::papel::Papel;

pub static SERIAL: Mutex<()> = Mutex::const_new(());
pub const ROTA: &str = "/accounts/{id}/moderation";
pub const ROTA_CARTEIRA: &str = "/accounts/{id}/wallet-adjustments";
pub const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA$Zml4dHVyZQ";
pub const CORPO_BLOQUEIA: &str = r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#;
pub const CORPO_DESBLOQUEIA: &str = r#"{"blocked":false,"expected_blocked":true}"#;
pub const CORPO_AJUSTE: &str = r#"{"delta":-1500,"reason":"estorno manual","expected_coin":4000}"#;
pub struct Cenario {
    pub setup: PgPool,
    pub banco: Banco,
    pub conta: i64,
    pub staff: i64,
}

pub fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

pub fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

pub async fn preparar() -> Cenario {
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
    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    let conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'conta-teste', $2) RETURNING id",
    )
    .bind(staff)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 4000)")
        .bind(conta)
        .execute(&setup)
        .await
        .expect("criar carteira");
    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        conta,
        staff,
    }
}

pub async fn contar(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(pool)
        .await
        .expect("contar")
}

pub async fn estado_idempotencia_carteira(pool: &PgPool, chave: &str) -> String {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'POST' AND route = $1 AND key = $2",
    )
    .bind(ROTA_CARTEIRA)
    .bind(chave)
    .fetch_one(pool)
    .await
    .expect("estado da chave da carteira")
}

pub async fn estado_idempotencia(pool: &PgPool, chave: &str) -> String {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'POST' AND route = $1 AND key = $2",
    )
    .bind(ROTA)
    .bind(chave)
    .fetch_one(pool)
    .await
    .expect("estado da chave")
}
pub struct Processo(Child);

impl Drop for Processo {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn porta_livre() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

pub fn subir(endereco: &str) -> Processo {
    // Tokens de fixture: o processo não aceita mais token padrão. Só o alvo de teste os define.
    let filho = Command::new(env!("CARGO_BIN_EXE_wyd-admin"))
        .env("WYD_GATEWAY_BIND", endereco)
        .env("WYD_DB_URL_ADMIN", url_runtime())
        .env("WYD_ADMIN_SERVICE_TOKEN", "admin-token")
        .env("WYD_ADMIN_SERVICE_TOKEN_MODERATOR", "moderator-token")
        .env("WYD_ADMIN_SERVICE_TOKEN_MEMBER", "member-token")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir o binário");
    let processo = Processo(filho);
    let limite = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limite {
        if std::net::TcpStream::connect(endereco).is_ok() {
            return processo;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("processo não abriu {endereco}");
}

pub fn requisitar(endereco: &str, requisicao: &str) -> String {
    use std::io::{Read, Write};
    let mut conexao = std::net::TcpStream::connect(endereco).expect("conectar");
    conexao
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    conexao.write_all(requisicao.as_bytes()).unwrap();
    let mut resposta = String::new();
    conexao.read_to_string(&mut resposta).unwrap();
    resposta
}

pub fn corpo_http(resposta: &str) -> serde_json::Value {
    let corpo = resposta.split("\r\n\r\n").nth(1).expect("corpo HTTP");
    serde_json::from_str(corpo).expect("JSON da resposta")
}
