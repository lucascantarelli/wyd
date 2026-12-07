//! Transferência de estado: save em lote do personagem e fechamento da fila.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/transfer/save.md`. O SQL do lote mora em
//! [`crate::repo::pg`]; aqui ficam a transação, o CAS, o erro tipado e a ordem do shutdown.

pub mod save;
