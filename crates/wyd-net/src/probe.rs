//! Compatibilidade da sonda TCP de saúde (`N4`).
//!
//! A implementação mora no adaptador real em [`crate::adaptador::tokio::sonda`].

pub use crate::adaptador::tokio::sonda::{sondar, sondar_caminho, status_ok};
