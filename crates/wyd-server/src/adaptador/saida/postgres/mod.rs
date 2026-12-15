//! Adaptador de saída PostgreSQL: dreno da fila de entrega via `wyd-db`.

pub mod entrega;

pub use entrega::{Config, Dreno, DSN_ENV};
