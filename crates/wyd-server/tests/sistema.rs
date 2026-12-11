//! Alvo `sistema` — o servidor contra PostgreSQL 17 real.
//!
//! Um assunto, `delivery`: o dreno de `ops.delivery_queue` com a série aplicada. A feature `pg` mora
//! no assunto (`#![cfg(feature = "pg")]`), não em `required-features`: sem ela o alvo compila vazio em
//! vez de desaparecer.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "sistema/delivery_pg.rs"]
mod delivery_pg;
