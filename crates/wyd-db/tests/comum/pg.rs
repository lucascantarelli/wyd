//! Harness dos alvos que falam `sqlx` (a porta), separado do `psql` (o schema).
//!
//! `mod.rs` é incluído inteiro em cada alvo de sistema; deixar o pool lá produziria função morta nos
//! alvos que só usam `psql`. Aqui cada alvo inclui só o que usa.

use std::env;

/// DSN do alvo que fala `sqlx`.
///
/// `WYD_DB_TEST_DSN` é o nome próprio deste caminho; `WYD_DB_TEST_URL` continua aceito porque é a
/// variável que o service container do CI já publica em loopback.
pub fn dsn_sqlx() -> String {
    env::var("WYD_DB_TEST_DSN")
        .or_else(|_| env::var("WYD_DB_TEST_URL"))
        .unwrap_or_else(|_| {
            panic!("defina WYD_DB_TEST_DSN (ou WYD_DB_TEST_URL) para os alvos que usam sqlx")
        })
}

/// Pool `sqlx` do alvo de porta; falha nomeando a variável, nunca a DSN.
pub async fn pool_sqlx() -> sqlx::PgPool {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&dsn_sqlx())
        .await
        .unwrap_or_else(|_| panic!("não abriu o pool de teste; confira WYD_DB_TEST_DSN"))
}
