#![cfg(feature = "pg")]

//! Dreno de `ops.delivery_queue` pelo `wyd-server` contra PostgreSQL 17 real.
//!
//! O teste usa `WYD_SERVER_TEST_URL` (superusuário) para preparar fixtures e deriva a DSN de
//! runtime com `options=-c role=wyd_game`, de modo que o dreno rode com o mesmo papel de produção
//! sem exigir senha de papel. A base precisa ter a série aplicada pelo runner como `wyd_migrator`
//! (default privileges de `game` e `ops` para `wyd_game`).
//!
//! Prova: uma passagem aplica o ouro e fecha a entrega inválida como `failed`; a segunda passagem
//! não credita de novo.

use std::env;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use wyd_server::adaptador::saida::postgres::{Config, Dreno};

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA$Zml4dHVyZQ";
const CHAVE_OK: &str = "00000000-0000-4000-8000-000000000001";
const CHAVE_FALHA: &str = "00000000-0000-4000-8000-000000000002";

fn url_setup() -> String {
    env::var("WYD_SERVER_TEST_URL")
        .or_else(|_| env::var("WYD_DB_TEST_DSN"))
        .expect("defina WYD_SERVER_TEST_URL (superusuario) para o alvo pg")
}

/// DSN que abre a conexão como superusuário e troca para `wyd_game` no startup.
fn url_wyd_game() -> String {
    let base = url_setup();
    let separador = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separador}options=-c%20role%3Dwyd_game")
}

async fn limpar(pool: &PgPool) {
    sqlx::query(
        "TRUNCATE ops.delivery_queue, game.account_ledger, game.account_wallet,
                  game.account, game.character, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(pool)
    .await
    .expect("limpar fixtures");
}

#[tokio::test]
async fn drena_como_wyd_game_e_reentrega_nao_duplica() {
    let (setup, ativa) = semear_fila().await;
    let dreno = confere_primeira_passagem(&setup, ativa).await;
    confere_segunda_passagem(&setup, ativa, &dreno).await;
    limpar(&setup).await;
}

/// Prepara pessoa, conta ativa, conta fechada e as duas entregas na fila.
async fn semear_fila() -> (PgPool, i64) {
    let setup = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    limpar(&setup).await;

    let pessoa: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('dreno-pg@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar pessoa");
    let ativa: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'dreno.ativa', $2) RETURNING id",
    )
    .bind(pessoa)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta ativa");
    let fechada: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash, status, closed_at)
         VALUES ($1, 2, 'dreno.fechada', $2, 'closed', now()) RETURNING id",
    )
    .bind(pessoa)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta fechada");

    sqlx::query(
        "INSERT INTO ops.delivery_queue (idempotency_key, kind, account_id, gold_amount)
         VALUES ($1::uuid, 'gold', $2, 500), ($3::uuid, 'gold', $4, 100)",
    )
    .bind(CHAVE_OK)
    .bind(ativa)
    .bind(CHAVE_FALHA)
    .bind(fechada)
    .execute(&setup)
    .await
    .expect("enfileirar entregas");

    (setup, ativa)
}

/// Uma passagem aplica o ouro e fecha a entrega inválida como `failed`.
async fn confere_primeira_passagem(setup: &PgPool, ativa: i64) -> Dreno {
    let dreno = Dreno::conectar(&Config {
        url: url_wyd_game(),
        intervalo: Duration::from_millis(10),
        lote: 8,
    })
    .await
    .expect("conectar como wyd_game");

    let relatorio = dreno.uma_passagem().await.expect("primeira passagem");
    assert_eq!((relatorio.applied, relatorio.failed), (1, 1));

    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(ativa)
            .fetch_one(setup)
            .await
            .expect("carteira creditada");
    assert_eq!(saldo, 500);

    let (delta, saldo_ledger, motivo): (i64, i64, String) = sqlx::query_as(
        "SELECT delta, balance_after, reason FROM game.account_ledger WHERE account_id = $1",
    )
    .bind(ativa)
    .fetch_one(setup)
    .await
    .expect("lançamento do grant");
    assert_eq!((delta, saldo_ledger, motivo.as_str()), (500, 500, "grant"));

    let (status_ok, status_falha, falha): (String, String, Option<String>) = sqlx::query_as(
        "SELECT (SELECT status FROM ops.delivery_queue WHERE idempotency_key = $1::uuid),
                (SELECT status FROM ops.delivery_queue WHERE idempotency_key = $2::uuid),
                (SELECT failure_reason FROM ops.delivery_queue WHERE idempotency_key = $2::uuid)",
    )
    .bind(CHAVE_OK)
    .bind(CHAVE_FALHA)
    .fetch_one(setup)
    .await
    .expect("estado da fila");
    assert_eq!(status_ok, "applied");
    assert_eq!(status_falha, "failed");
    assert!(falha.is_some_and(|texto| texto.contains("fechada")));

    dreno
}

/// A segunda passagem não credita de novo nem cria lançamento.
async fn confere_segunda_passagem(setup: &PgPool, ativa: i64, dreno: &Dreno) {
    let vazio = dreno.uma_passagem().await.expect("segunda passagem");
    assert_eq!((vazio.applied, vazio.failed), (0, 0));
    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(ativa)
            .fetch_one(setup)
            .await
            .expect("saldo estável");
    assert_eq!(saldo, 500, "reentrega não credita de novo");
    let lancamentos: i64 =
        sqlx::query_scalar("SELECT count(*) FROM game.account_ledger WHERE account_id = $1")
            .bind(ativa)
            .fetch_one(setup)
            .await
            .expect("ledger estável");
    assert_eq!(lancamentos, 1);
}
