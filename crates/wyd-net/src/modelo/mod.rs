//! Tipos de valor do transporte, sem IO nem política (`N2`/`N3`).
//!
//! O modelo reúne identidade, limites e o perfil medido usados pelo domínio e pelos
//! adaptadores. Nenhum arquivo daqui importa Tokio, socket ou relógio.

pub mod identidade;
pub mod limite;
pub mod perfil;
