//! Fachada do módulo de canonização RFC 8785.
//!
//! O código mora em [`crate::dominio::canonizacao`]. Este caminho continua como fachada da API
//! pública histórica.

pub use crate::dominio::canonizacao::{canonicalize, canonicalize_str, CanonError};
