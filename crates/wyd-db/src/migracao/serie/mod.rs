//! Camada pura do runner: versões, checksum, SQL, arquivo, série e plano.

pub mod aplicada;
pub mod arquivo;
pub mod conjunto;
pub mod plano;
pub mod soma_verificacao;
pub mod sql;
pub mod versao;

pub use aplicada::MigracaoAplicada;
pub use arquivo::{parse, FileError, MigracaoArquivo};
pub use conjunto::{ConjuntoMigracoes, ErroConjunto};
pub use plano::{plan, Desvio, Plano, TipoDesvio};
pub use soma_verificacao::{SomaVerificacao, SomaVerificacaoError};
pub use sql::{Sql, SqlTextError};
pub use versao::{Slug, SlugError, Versao, VersaoError};
