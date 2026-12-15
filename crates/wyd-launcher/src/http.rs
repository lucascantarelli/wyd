//! Download dos arquivos do patch — fachada do adaptador HTTP.
//!
//! O driver `reqwest` bloqueante mora em [`crate::adaptador::http`]; esta fachada mantém os
//! caminhos públicos históricos [`FonteHttp`], [`HttpError`], [`Progresso`] e [`TEMPO_LIMITE`].

pub use crate::adaptador::http::{FonteHttp, HttpError, Progresso, TEMPO_LIMITE};
