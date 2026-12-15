//! Modelo de valores do fio: cabeçalho, opcode e limites.
//!
//! Tipos puros, sem IO. O modelo não conhece payload nem quadro.

pub mod cabecalho;
pub mod limites;
pub mod opcode;

pub use cabecalho::{Header, HeaderError, APP_VERSION, SKIPCHECKTICK};
pub use limites::{HEADER_SIZE, INITCODE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
pub use opcode::{
    Flow, Opcode, FLAG_CLIENT2GAME, FLAG_DB2GAME, FLAG_DB2NP, FLAG_GAME2CLIENT, FLAG_GAME2DB,
    FLAG_NEW, FLAG_NP2DB,
};
