//! Tipos do cenário dos bots, sem rede nem execução (`B2`).
//!
//! O modelo guarda o cenário, o passo esperado, a expectativa e o passo observado. A
//! avaliação pura fica em [`crate::dominio`] e a execução em `qa_bot`, `load_bot`,
//! `coexistence_bot` e `scenario_runner`.

pub mod cenario;
pub mod expectativa;
pub mod passo;
