//! Portas do runner.
//!
//! `async fn` em trait é warning por padrão e o gate roda `clippy -D warnings`;
//! nenhum chamador usa `tokio::spawn`, todos aguardam o futuro. Se um chamador
//! passar a exigir `Send`, a troca é na assinatura, não neste `allow`.
#![allow(async_fn_in_trait)]

pub mod historico;
pub mod trava;
pub mod fonte;
pub mod unidade_de_trabalho;

pub use historico::{Ledger, LedgerError};
pub use trava::{AdvisoryLock, LockError};
pub use fonte::{LoadedFile, Source, SourceError};
pub use unidade_de_trabalho::{MigrationExecutor, MigrationTxn, ServerInfo, SqlError};
