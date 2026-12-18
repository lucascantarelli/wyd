//! Adaptadores concretos do `wyd-net` (`N4`).
//!
//! As portas de [`crate::porta`] continuam substituíveis; o driver real de TCP, tarefas e
//! timeouts mora em [`tokio`]. Nenhuma regra de admissão, taxa ou sessão é decidida aqui.

pub mod tokio;
