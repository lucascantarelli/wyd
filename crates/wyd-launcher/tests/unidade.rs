//! Alvo `unidade` — API pública pura, sem arquivo, rede nem processo.
//!
//! O Cargo descobre `tests/unidade.rs`, então o `Cargo.toml` não precisa de bloco `[[test]]`.
//! Os assuntos ficam em `tests/unidade/`.
//!
//! Os outros dois alvos:
//!
//! - `tests/contrato.rs` — lê fixture, golden ou schema publicado;
//! - `tests/integracao.rs` — compõe módulos, usa disco temporário, rede local ou processo.

#[path = "unidade/api_publica.rs"]
mod api_publica;

#[path = "unidade/ciclo-assinatura.rs"]
mod ciclo_assinatura;

#[path = "unidade/hash.rs"]
mod hash;

#[path = "unidade/rfc8785.rs"]
mod rfc8785;

#[path = "unidade/wyt.rs"]
mod wyt;
