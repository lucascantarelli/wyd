//! Fachada do módulo de assinatura Ed25519.
//!
//! O código mora em [`crate::dominio::assinatura`]. Este caminho público continua até os
//! chamadores migrarem para a nova camada.

pub use crate::dominio::assinatura::{
    hex_fixo, hexadecimal, ler_chave, ler_chaves, verificar, PublicKey, SignatureError, TrustStore,
};
