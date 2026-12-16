//! Fachada do módulo de assinatura Ed25519.
//!
//! O código mora em [`crate::dominio::assinatura`]. Este caminho continua como fachada da API
//! pública histórica.

pub use crate::dominio::assinatura::{
    hex_fixo, hexadecimal, ler_chave, ler_chaves, verificar, PublicKey, SignatureError, TrustStore,
};
