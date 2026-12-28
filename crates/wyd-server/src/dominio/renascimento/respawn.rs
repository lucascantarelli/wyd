//! Regra de produto do respawn automático (`G-03`).
//!
//! O prazo de 180 s é regra de produto do dono (2026-12-28), não valor da referência
//! nem do cliente 7662: o build de referência só tem `Restart` C2S. O prazo é uma
//! função pura sobre o relógio injetável do CPSock.

/// Prazo de produto do respawn automático após a morte, em segundos.
pub const RESPAWN_AUTOMATICO_SEGUNDOS: u64 = 180;

/// `true` quando o tempo desde a morte já cumpriu o prazo de produto de 180 s.
///
/// Um relógio que volta no tempo não expira o prazo (`saturating_sub`).
#[must_use]
pub fn respawn_automatico_vencido(morto_em_segundos: i64, agora_segundos: i64) -> bool {
    let prazo = i64::try_from(RESPAWN_AUTOMATICO_SEGUNDOS).unwrap_or(i64::MAX);
    agora_segundos.saturating_sub(morto_em_segundos) >= prazo
}
