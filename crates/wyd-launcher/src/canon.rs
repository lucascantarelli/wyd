//! Fachada do módulo de canonização RFC 8785.
//!
//! O código mora em [`crate::dominio::canonizacao`]. Este caminho público continua até os
//! chamadores migrarem para a nova camada.

pub use crate::dominio::canonizacao::{canonicalize, canonicalize_str, CanonError};
