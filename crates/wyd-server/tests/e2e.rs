//! Alvo `e2e` — o binário real, do `main` ao socket.
//!
//! `processo` sobe, responde `/health` e reinicia; `composicao` exercita o ciclo de canal sem vazar;
//! `login` sobe o binário e manda os quatro casos de `_MSG_AccountLogin`. É a prova da fiação do `main`.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "e2e/composicao.rs"]
mod composicao;

#[path = "e2e/login_do_binario.rs"]
mod login_do_binario;

#[path = "e2e/processo.rs"]
mod processo;
