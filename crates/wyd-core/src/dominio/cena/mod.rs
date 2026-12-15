//! Regras de espaço da cena (`C2`).
//!
//! A colisão por tiles segue `H` (`LCORE-15`) até o catálogo de mapas do `wyd-db`; só o
//! limite retangular existe nesta fatia.

pub mod area;

pub use area::Cena;
