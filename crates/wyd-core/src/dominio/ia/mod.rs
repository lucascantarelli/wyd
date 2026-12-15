//! IA de mob determinística, separada em percepção e decisão (`C2`).

pub mod decisao;
pub mod percepcao;

pub use decisao::{passo, trajetoria};
pub use percepcao::{EstadoMob, Percepcao};
