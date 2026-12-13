//! Porta do gateway do portal: contrato que o `wyd-admin` consome.
//!
//! O SQL mora em `crate::adaptador::postgres::portal`; esta porta só reexporta a superfície que o
//! admin chama, por assunto.

pub use crate::adaptador::postgres::portal::erro::ErroPortalSql;
pub use crate::adaptador::postgres::portal::{auth, cms, conta, leitura, login, mercado};
