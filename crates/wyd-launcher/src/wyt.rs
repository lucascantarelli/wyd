//! Decodificador do `.wyt` — fachada do adaptador de formato.
//!
//! O decodificador mora em [`crate::adaptador::formato::wyt`]; esta fachada mantém os caminhos
//! públicos históricos [`decode`], [`Wyt`], [`WytError`], [`MAGIC`], [`PIXEL_OFFSET`],
//! [`TRAILER_LEN`] e [`BPP_ACEITOS`].

pub use crate::adaptador::formato::wyt::{
    decode, Wyt, WytError, BPP_ACEITOS, MAGIC, PIXEL_OFFSET, TRAILER_LEN,
};
