//! Avaliação pura dos bots (`B2`): invariantes e veredito.
//!
//! O domínio não conhece TCP, HTTP, thread, relógio do sistema nem terminal. Cenário,
//! passo e expectativa entram como dados de [`crate::modelo`]; a execução fica em [`crate::aplicacao`].

pub mod invariantes;
pub mod veredito;
