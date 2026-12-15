//! Compatibilidade: reexporta o catálogo de [`crate::modelo::opcode`].

pub use crate::modelo::opcode::{
    Flow, Opcode, FLAG_CLIENT2GAME, FLAG_DB2GAME, FLAG_DB2NP, FLAG_GAME2CLIENT, FLAG_GAME2DB,
    FLAG_NEW, FLAG_NP2DB,
};
