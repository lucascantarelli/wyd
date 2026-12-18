//! Compatibilidade do transporte TCP (`N4`).
//!
//! A porta [`crate::porta::transporte::Transporte`] mora em `porta/`; o driver real de
//! TCP, tarefas e timeouts mora em `crate::adaptador::tokio`. Este módulo mantém o
//! caminho público histórico para chamadores e testes.

pub use crate::adaptador::tokio::servidor::{ConexaoTokio as Conexao, ListenerTokio as Listener};
pub use crate::modelo::limite::MAX_BLOCO;
