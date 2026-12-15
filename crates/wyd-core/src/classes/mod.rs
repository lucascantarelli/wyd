//! Compatibilidade das classes (`C2`).
//!
//! Classe, ficha e estilo moram em [`crate::dominio::personagem`]; a classe é separada
//! da habilidade, que vive em [`crate::dominio::habilidade`].

pub use crate::dominio::personagem::{Classe, Estilo, Ficha};
