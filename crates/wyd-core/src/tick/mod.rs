//! Fachada de compatibilidade do tick (`C3`).
//!
//! A orquestração mora em [`crate::aplicacao::tick`] e os sistemas em [`crate::sistema`];
//! este caminho mantém `wyd_core::tick::{Simulacao, Sorteio}` para os consumidores
//! existentes, como `wyd-server`.

pub use crate::aplicacao::tick::{Simulacao, Sorteio};
