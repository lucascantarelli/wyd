//! Harness compartilhado dos testes de sistema.
#![cfg(feature = "pg")]

#[path = "banco.rs"]
pub mod banco;

#[path = "tls.rs"]
pub mod tls;
