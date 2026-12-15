//! Quadro completo: leitura, escrita e validação de um frame CPSock.
//!
//! A leitura de bytes fica em [`leitura`], a validação de contrato e o contrato
//! de payload em [`validacao`], e a escrita de quadro em [`escrita`].

pub(crate) mod campos;
pub mod escrita;
pub mod leitura;
pub mod validacao;

pub use escrita::write_frame;
pub use leitura::{split_frame, split_frame_exact, FrameBuffer};
pub use validacao::{
    fixed_string, inspect, inspect_exact, nul_trimmed, validate_size, write_fixed_string,
    FrameError, PayloadError, ValidFrame, WireField, WirePayload,
};
