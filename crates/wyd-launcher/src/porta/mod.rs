//! Portas de saída do launcher — contratos que a aplicação usa para falar com o mundo.
//!
//! Nenhuma porta chama driver, rede ou filesystem: os adaptadores ficam em
//! [`crate::adaptador`] e entram por injeção nos casos de uso de [`crate::aplicacao`].

pub mod arquivo;
pub mod canais;
pub mod fonte_http;
pub mod processo;
pub mod relogio;
