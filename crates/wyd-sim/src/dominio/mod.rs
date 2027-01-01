//! Regras puras do `wyd-sim`, uma família por arquivo (`S2`).
//!
//! Nenhum arquivo daqui lê arquivo, socket, relógio ou banco. Aritmética, dano, acerto,
//! drop, regeneração e progressão são funções puras; a composição fica em
//! [`crate::aplicacao`].

pub mod acerto;
pub mod aritmetica;
pub mod combate;
pub mod dano;
pub mod drop;
pub mod economia;
pub mod fadas;
pub mod movimento;
pub mod progressao;
pub mod recompensa;
pub mod regeneracao;
