//! Adaptador de saída PostgreSQL: dreno da fila de entrega e sessão via `wyd-db`.

pub mod checkpoint;
pub mod contas;
pub mod entrega;
pub mod npc;
pub mod sessao;

pub use checkpoint::CheckpointPostgres;
pub use entrega::{Config, Dreno, DSN_ENV};
pub use sessao::SessaoPostgres;
