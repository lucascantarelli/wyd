//! Regra pura do núcleo, separada por assunto (`C2`).
//!
//! Nenhum módulo daqui importa `porta`, `adaptador`, `tokio`, `sqlx` ou socket. Cada
//! assunto tem seu arquivo: personagem, combate, habilidade, missão, cena e IA.

pub mod cena;
pub mod combate;
pub mod habilidade;
pub mod ia;
pub mod missao;
pub mod personagem;
