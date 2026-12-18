//! Codec: transformação `pKeyWord`, checksum e primitivas numéricas.
//!
//! Só declara e re-exporta; a lógica mora em cada módulo.

pub mod checksum;
pub mod numero;
pub mod ofuscacao;

pub use checksum::{
    check as check_checksum, verify as verify_checksum, ChecksumOutcome, ChecksumPolicy,
};
pub use numero::WireField;
pub use ofuscacao::{decode_in_place, encode_in_place, TransformError, KEYWORD_OFFSET};
