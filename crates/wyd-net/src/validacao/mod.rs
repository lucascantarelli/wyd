//! Validação de quadro local (`RF-NET-005`, `N2`).
//!
//! O módulo separa o limite de valor (`modelo::limite`) do harness de enquadramento.
//! O layout real do fio continua bloqueado por `LPRT-03`; aqui só existe o harness local.

pub mod quadro;

pub use crate::modelo::limite::MAX_QUADRO;
pub use quadro::{enquadrar, ler_quadro, log_descarte, Quadro};
