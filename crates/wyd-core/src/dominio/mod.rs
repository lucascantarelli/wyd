//! Regra pura do núcleo, separada por assunto (`C2`).
//!
//! Nenhum módulo daqui importa `porta`, `adaptador`, `tokio`, `sqlx` ou socket. Cada
//! assunto tem seu arquivo: personagem, combate, habilidade, missão, cena e IA.

pub mod arch;
pub mod arch_consumo;
pub mod cena;
pub mod combate;
pub mod exp_equipe;
pub mod habilidade;
pub mod ia;
pub mod missao;
pub mod party;
pub mod personagem;
pub mod troca;
