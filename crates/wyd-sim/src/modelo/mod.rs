//! Tipos de valor do `wyd-sim`, sem fórmula nem IO (`S2`).
//!
//! O modelo carrega unidade (basis points), entrada de dano, divisor de drop, estado de
//! nível e resultado de round. As fórmulas ficam em [`crate::dominio`] e a composição em
//! [`crate::aplicacao`].

pub mod atributos;
pub mod dano;
pub mod dinheiro;
pub mod item;
pub mod nivel;
pub mod rodada;
