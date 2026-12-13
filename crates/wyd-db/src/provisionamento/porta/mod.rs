//! Contratos do provisionamento.
//!
//! `async_fn_in_trait` fica permitido aqui: o `executar` é aguardado com `block_on`
//! pelo binário e pelos testes, nunca por `tokio::spawn`.
#![allow(async_fn_in_trait)]

pub mod aplicador;
pub mod catalogo;

pub use aplicador::{Aplicador, ErroAplicador};
pub use catalogo::{Catalogo, ErroCatalogo};
