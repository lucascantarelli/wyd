//! Acumulador de stream TCP para frames CPSock.
//!
//! [`split_frame`](super::frame::split_frame) exige o frame inteiro. Este módulo
//! guarda os bytes que ainda não formam um frame e entrega um frame por vez,
//! inclusive quando uma única leitura contém vários frames coalescidos.
//!
//! Bytes nunca causam panic: `next_frame` devolve [`FrameError`] tipado e, no
//! caminho de erro, não consome o buffer — o chamador decide se limpa ou encerra.

use super::frame::{split_frame, FrameError};
use super::header::HEADER_SIZE;

/// Buffer de recepção que preserva a fronteira dos frames.
#[derive(Debug, Default)]
pub struct FrameBuffer {
    bytes: Vec<u8>,
}

impl FrameBuffer {
    /// Buffer vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    /// Buffer vazio com capacidade inicial reservada.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(capacity),
        }
    }

    /// Quantidade de bytes ainda não emitidos.
    #[must_use]
    pub fn buffered(&self) -> usize {
        self.bytes.len()
    }

    /// `true` quando não há bytes pendentes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Descarta todos os bytes pendentes.
    pub fn clear(&mut self) {
        self.bytes.clear();
    }

    /// Anexa uma leitura de rede; pode conter zero, um ou vários frames.
    pub fn extend(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// Emite o próximo frame completo, ou `None` se ainda faltam bytes.
    ///
    /// O frame é removido do buffer somente depois de `Size` e de todos os
    /// bytes do corpo estarem presentes. Um `Size` inválido devolve erro sem
    /// drenar o prefixo, permitindo diagnóstico ou [`Self::clear`].
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        if self.bytes.len() < HEADER_SIZE {
            return Ok(None);
        }
        let (_, declared) = split_frame(&self.bytes)?;
        let frame = self.bytes[..declared].to_vec();
        self.bytes.drain(..declared);
        Ok(Some(frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::header::Header;
    use crate::wire::opcode::Opcode;

    fn frame(size: usize, id: u16) -> Vec<u8> {
        let mut buf = vec![0u8; size];
        Header {
            size: size as u16,
            key_word: 0,
            checksum: 0,
            message_type: Opcode::Action.wire(),
            id,
            client_tick: 1,
        }
        .encode(&mut buf)
        .expect("cabeçalho cabe no frame");
        buf
    }

    #[test]
    fn partial_frame_is_buffered_until_the_last_byte() {
        let packet = frame(20, 1);
        let mut buffer = FrameBuffer::new();

        buffer.extend(&packet[..5]);
        assert_eq!(buffer.next_frame(), Ok(None));
        assert_eq!(buffer.buffered(), 5);

        buffer.extend(&packet[5..11]);
        assert_eq!(buffer.next_frame(), Ok(None));
        assert_eq!(buffer.buffered(), 11);

        buffer.extend(&packet[11..]);
        assert_eq!(buffer.next_frame(), Ok(Some(packet)));
        assert!(buffer.is_empty());
    }

    #[test]
    fn coalesced_frames_are_emitted_one_per_call() {
        let first = frame(20, 1);
        let second = frame(24, 2);
        let mut buffer = FrameBuffer::with_capacity(44);
        buffer.extend(&first);
        buffer.extend(&second);

        assert_eq!(buffer.next_frame(), Ok(Some(first)));
        assert_eq!(buffer.buffered(), 24);
        assert_eq!(buffer.next_frame(), Ok(Some(second)));
        assert_eq!(buffer.buffered(), 0);
        assert_eq!(buffer.next_frame(), Ok(None));
    }

    #[test]
    fn invalid_size_is_reported_without_draining_bytes() {
        let mut bad = vec![0u8; HEADER_SIZE];
        Header {
            size: 11,
            key_word: 0,
            checksum: 0,
            message_type: Opcode::Action.wire(),
            id: 1,
            client_tick: 1,
        }
        .encode(&mut bad)
        .expect("cabeçalho");
        let mut buffer = FrameBuffer::new();
        buffer.extend(&bad);

        assert_eq!(
            buffer.next_frame(),
            Err(FrameError::SizeOutOfRange { size: 11 })
        );
        assert_eq!(buffer.buffered(), HEADER_SIZE);

        buffer.clear();
        let valid = frame(20, 3);
        buffer.extend(&valid);
        assert_eq!(buffer.next_frame(), Ok(Some(valid)));
    }

    #[test]
    fn oversized_size_is_rejected_too() {
        let mut bad = vec![0u8; HEADER_SIZE];
        Header {
            size: 8193,
            key_word: 0,
            checksum: 0,
            message_type: Opcode::Action.wire(),
            id: 1,
            client_tick: 1,
        }
        .encode(&mut bad)
        .expect("cabeçalho");
        let mut buffer = FrameBuffer::new();
        buffer.extend(&bad);

        assert_eq!(
            buffer.next_frame(),
            Err(FrameError::SizeOutOfRange { size: 8193 })
        );
        assert_eq!(buffer.buffered(), HEADER_SIZE);
    }
}
