//! Adaptador de saída em arquivo: contas `login:hash` do login de desenvolvimento.

pub mod contas;

pub use contas::{hash_de_senha, Contas, ErroContas};
