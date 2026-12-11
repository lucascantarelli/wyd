//! Alvo `sistema` — os sete cenários que exigem PostgreSQL 17 e a série de migrações.
//!
//! Era um alvo `[[test]]` por assunto, todos com `required-features = ["pg"]`. Agora é um alvo
//! só: o Cargo descobre `tests/sistema.rs`, os assuntos ficam em `tests/sistema/` e entram por
//! `#[path] mod`.
//!
//! A feature `pg` continua declarada no `Cargo.toml`. A exigência dela mora em cada assunto
//! (`#![cfg(feature = "pg")]`), então sem a feature o alvo compila vazio — o mesmo estado de antes,
//! quando `required-features` escondia os sete alvos.
//!
//! Os DSNs são `WYD_ADMIN_TEST_URL` (superusuário, para montar o cenário) e `WYD_DB_URL_ADMIN`
//! (runtime no papel `wyd_admin`); sem eles, os testes falham ao abrir conexão.

#[path = "sistema/auditoria.rs"]
mod auditoria;

#[path = "sistema/canais.rs"]
mod canais;

#[path = "sistema/conta.rs"]
mod conta;

#[path = "sistema/custodia.rs"]
mod custodia;

#[path = "sistema/economia.rs"]
mod economia;

#[path = "sistema/integracao_pg.rs"]
mod integracao_pg;

#[path = "sistema/kick_broadcast.rs"]
mod kick_broadcast;

#[path = "sistema/conteudo.rs"]
mod conteudo;

// Skeleton: o assunto existe e ainda não tem cenário (`LAC-ADM-01`).
#[path = "sistema/papel.rs"]
mod papel;
