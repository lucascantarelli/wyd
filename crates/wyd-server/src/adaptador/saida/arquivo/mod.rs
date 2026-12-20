//! Adaptador de saída em arquivo: contas `login:hash[:pin_hash]` do login de desenvolvimento.

pub mod contas;

pub use contas::{hash_de_pin, hash_de_senha, Contas, ErroContas};
