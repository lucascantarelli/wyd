//! Hash estável de relatório — FNV-1a de 64 bits.
//!
//! O cenário do `wyd-sim` e o relatório do `wyd-bots` citam um hash do próprio texto para
//! provar que duas execuções com a mesma entrada dão o mesmo artefato. A implementação
//! mora aqui, uma vez só (`ORG-03` da pauta do `wyd-ops`); nenhum dos dois crates mantém
//! cópia.

/// FNV-1a de 64 bits: determinístico e independente de plataforma.
///
/// O mesmo byte de entrada produz o mesmo número em qualquer arquitetura, e por isso o
/// hash serve de prova num relatório citado.
#[must_use]
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
