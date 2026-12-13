//! Modelo puro do provisionamento: estado desejado, observado e plano.

pub mod observado;
pub mod papeis;
pub mod plano;

pub use observado::PapelObservado;
pub use papeis::{gerar, vinculos, EspecificacaoPapel, PAPEIS, PAPEL_DONO, PAPEL_MIGRADOR};
pub use plano::{plan, Desvio, Etapa, Plano};
