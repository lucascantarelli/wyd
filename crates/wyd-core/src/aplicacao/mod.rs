//! Casos de uso e orquestração do `wyd-core` (`C3`).
//!
//! A aplicação ordena os sistemas do tick e coordena o estado em memória; ela não abre
//! socket, arquivo nem SQL e não contém regra de jogo duplicada do domínio.

pub mod bau;
pub mod comercio;
pub mod quest;
pub mod recompensa;
pub mod sessao;
pub mod tick;
pub mod vida;
