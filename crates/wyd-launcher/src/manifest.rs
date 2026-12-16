//! Fachada do modelo e da validação do manifesto.
//!
//! Os tipos vivem em [`crate::modelo::manifesto`] e a validação em
//! [`crate::dominio::verificacao`]. Este caminho continua como fachada da API pública histórica.

pub use crate::dominio::verificacao::{is_semver, is_sha256, ManifestError};
pub use crate::modelo::manifesto::{FileEntry, Manifest, SCHEMA};
