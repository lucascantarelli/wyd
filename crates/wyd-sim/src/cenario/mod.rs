//! Cenário determinístico e relatório citável (`WYDSIM-F2`, `S4`).
//!
//! O cenário é adaptador de teste e de ferramenta: orquestra
//! [`crate::aplicacao::resolver_ataque`] sem recalcular fórmula. A entrada, a execução e o
//! relatório vivem em módulos próprios; o caminho histórico [`crate::scenario`] continua
//! público por reexportação.

pub mod entrada;
pub mod execucao;
pub mod relatorio;

pub use crate::modelo::rodada::Round;
pub use entrada::Cenario;
pub use execucao::executar;
pub use relatorio::{hash_hex, Relatorio};
