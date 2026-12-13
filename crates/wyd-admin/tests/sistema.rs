//! Alvo `sistema` — os cenários que exigem PostgreSQL 17 e a série de migrações.
//!
//! O Cargo descobre `tests/sistema.rs`; o harness fica em `tests/comum/` e os
//! assuntos em `tests/sistema/`. A feature `pg` continua no `Cargo.toml`, e a
//! exigência dela mora em cada assunto (`#![cfg(feature = "pg")]`).
//!
//! Os DSNs são `WYD_ADMIN_TEST_URL` (superusuário, para montar o cenário) e
//! `WYD_DB_URL_ADMIN` (runtime no papel `wyd_admin`); sem eles, os testes falham
//! ao abrir conexão.

#[path = "comum/mod.rs"]
mod comum;

#[path = "sistema/auditoria.rs"]
mod auditoria;

#[path = "sistema/canais.rs"]
mod canais;

#[path = "sistema/carteira/mod.rs"]
mod carteira;

#[path = "sistema/conta.rs"]
mod conta;

#[path = "sistema/conteudo.rs"]
mod conteudo;

#[path = "sistema/custodia.rs"]
mod custodia;

#[path = "sistema/economia.rs"]
mod economia;

#[path = "sistema/kick_broadcast.rs"]
mod kick_broadcast;

#[path = "sistema/moderacao/mod.rs"]
mod moderacao;

// Skeleton: o assunto existe e ainda não tem cenário (`LAC-ADM-01`).
#[path = "sistema/papel.rs"]
mod papel;

#[path = "sistema/portal.rs"]
mod portal;

#[path = "sistema/processo.rs"]
mod processo;

#[path = "sistema/sessao_portal.rs"]
mod sessao_portal;
