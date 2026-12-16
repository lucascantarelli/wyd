//! Portas de saída do domínio (`C0`/`C4`).
//!
//! O core declara o contrato e não conhece banco nem transporte. As implementações de
//! produção vivem nos adaptadores; a memória atende ao contrato e aos testes do domínio.

pub mod core_repository;
pub mod eventos;
pub mod persistencia;
pub mod relogio;
