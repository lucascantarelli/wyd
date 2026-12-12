//! Regra pura do agregado personagem.
//!
//! Sem IO, sem sqlx. Funções de validação e cálculo que não dependem de banco.

/// Valida se um slot de mochila (0-79) é válido.
#[must_use]
pub fn slot_valido(slot: u8) -> bool {
    slot < 80
}
