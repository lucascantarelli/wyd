//! Compatibilidade do modelo de quest (`C2`).
//!
//! A regra de estado mora em [`crate::dominio::missao`]; este módulo mantém o caminho
//! público histórico.

pub use crate::dominio::missao::{EstadoQuest, Objetivo, Quest};
