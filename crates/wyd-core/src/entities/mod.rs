//! Compatibilidade do ECS mínimo (`C2`).
//!
//! Os tipos de valor moram em [`crate::modelo`]; este módulo mantém o caminho público
//! histórico para chamadores e testes.

pub use crate::modelo::{atributos::Entidade, id::EntityId, mundo::Mundo, posicao::Ponto};
