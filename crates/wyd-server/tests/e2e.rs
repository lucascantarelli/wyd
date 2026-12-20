//! Alvo `e2e` — o binário real, do `main` ao socket.
//!
//! `processo` sobe, responde `/health` e reinicia; `composicao` exercita o ciclo de canal sem vazar;
//! `login` sobe o binário e manda os quatro casos de `_MSG_AccountLogin`; `login_com_dsn` exercita o
//! login real contra servidores já em execução (Compose/processo) nos dois canais com PostgreSQL e DSN; `login_comum`
//! concentra os helpers de login usados pelos e2e de login. É a prova da fiação do `main`.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "e2e/composicao.rs"]
mod composicao;

#[path = "suporte/login_comum.rs"]
mod login_comum;

#[path = "suporte/tls_comum.rs"]
mod tls_comum;

#[path = "e2e/login_com_dsn.rs"]
mod login_com_dsn;

#[path = "e2e/login_do_binario.rs"]
mod login_do_binario;

#[path = "e2e/login_dois_canais.rs"]
mod login_dois_canais;

#[path = "e2e/pin_sem_log.rs"]
mod pin_sem_log;

#[path = "e2e/processo.rs"]
mod processo;
