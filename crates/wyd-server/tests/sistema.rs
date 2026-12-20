//! Alvo `sistema` — o servidor contra PostgreSQL 17 real.
//!
//! Quatro assuntos: `delivery`, o dreno de `ops.delivery_queue`, `sessao`, a sessão/personagem
//! persistidos pelo adaptador de produção com a série aplicada, `pin`, o PIN/bloqueio/auditoria em
//! `game.account`/`ops.audit_log`, e `sessao_processo`, o processo real do `wyd-server` com cliente
//! CPSock via TCP contra PostgreSQL real. A feature `pg` mora no
//! assunto (`#![cfg(feature = "pg")]`), não em `required-features`: sem ela o alvo compila vazio
//! em vez de desaparecer.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`. O módulo de apoio
//! `login_comum` é o mesmo cliente CPSock usado pelo alvo `e2e`.

#[path = "suporte/login_comum.rs"]
mod login_comum;

#[path = "sistema/delivery_pg.rs"]
mod delivery_pg;

#[path = "sistema/sessao_pg.rs"]
mod sessao_pg;

#[path = "sistema/pin_pg.rs"]
mod pin_pg;

#[path = "sistema/pin_processo_pg.rs"]
mod pin_processo_pg;

#[path = "sistema/sessao_processo_pg.rs"]
mod sessao_processo_pg;

#[path = "sistema/troca_canal_pg.rs"]
mod troca_canal_pg;
