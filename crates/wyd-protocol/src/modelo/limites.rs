//! Limites e constantes de enquadramento CPSock.

/// Tamanho do `HEADER` em bytes.
pub const HEADER_SIZE: usize = 12;
/// Menor pacote válido: um `HEADER` puro (`MSG_STANDARD`).
pub const MIN_MESSAGE_SIZE: usize = HEADER_SIZE;
/// `MAX_MESSAGE_SIZE` de `CPSock.h:38`.
pub const MAX_MESSAGE_SIZE: usize = 8192;
/// Gate de conexão (`CPSock.h:40`): primeiros 4 bytes de toda conexão nova.
pub const INITCODE: u32 = 0x1F11_F311;

/// Tamanho dentro de `[MIN_MESSAGE_SIZE, MAX_MESSAGE_SIZE]`, se válido.
pub(crate) fn tamanho_valido(size: u16) -> Option<usize> {
    let size = usize::from(size);
    (MIN_MESSAGE_SIZE..=MAX_MESSAGE_SIZE)
        .contains(&size)
        .then_some(size)
}
