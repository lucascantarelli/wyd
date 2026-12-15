//! Compatibilidade: reexporta o cabeçalho de [`crate::modelo::cabecalho`].

pub use crate::modelo::cabecalho::{Header, HeaderError, APP_VERSION, SKIPCHECKTICK};
pub use crate::modelo::limites::{HEADER_SIZE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
