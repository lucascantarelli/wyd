//! Codecs dos formatos binários do cliente 7662: `Config.bin`, `serverlist.bin`/`sn.bin` e `.wyt`.
//!
//! Os tipos e as regras puras ficam em [`crate::modelo`] e [`crate::dominio`]; os adaptadores
//! traduzem bytes para os tipos e de volta, sem decidir confiança.

pub mod configuracao;
pub mod serverlist;
pub mod wyt;
