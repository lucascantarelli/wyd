//! Tipos de valor do transporte, sem IO nem política (`N2`).
//!
//! O modelo reúne identidade e limites usados pelo domínio e pelos adaptadores.
//! Nenhum arquivo daqui importa Tokio, socket ou relógio.

pub mod identidade;
pub mod limite;
