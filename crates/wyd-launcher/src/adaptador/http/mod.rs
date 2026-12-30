//! Adaptador HTTP bloqueante (`reqwest`) para a porta [`crate::porta::fonte_http::Fonte`].
//!
//! Implementa o download dos arquivos do patch com tempo limite e progresso; a confiança continua
//! no domínio e na aplicação, que conferem assinatura, tamanho e `sha256`.

pub mod canais;
mod fonte;

pub use canais::CanalHttp;
pub use fonte::{FonteHttp, HttpError, Progresso, TEMPO_LIMITE};
