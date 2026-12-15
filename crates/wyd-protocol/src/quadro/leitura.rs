//! Leitura e enquadramento de bytes CPSock.
//!
//! [`split_frame`] lê o cabeçalho e devolve o tamanho do frame a consumir;
//! [`FrameBuffer`] preserva a fronteira dos frames no stream e aceita frames
//! coalescidos. A validação de contrato mora em [`super::validacao`].

use super::validacao::{validate_size, FrameError};
use crate::modelo::limites::HEADER_SIZE;
use crate::modelo::Header;

/// Lê o cabeçalho e devolve também o tamanho do frame a consumir do stream.
pub fn split_frame(buf: &[u8]) -> Result<(Header, usize), FrameError> {
    if buf.len() < HEADER_SIZE {
        return Err(FrameError::BufferTooShort {
            needed: HEADER_SIZE,
            got: buf.len(),
        });
    }
    let header = Header::decode(buf).map_err(|_| FrameError::BufferTooShort {
        needed: HEADER_SIZE,
        got: buf.len(),
    })?;
    let declared = validate_size(header.size)?;
    if buf.len() < declared {
        return Err(FrameError::FrameIncomplete {
            declared,
            available: buf.len(),
        });
    }
    Ok((header, declared))
}

/// Lê o cabeçalho e exige que `buf` tenha exatamente o `Size` declarado.
///
/// Diferente de [`split_frame`], bytes depois do frame são erro
/// ([`FrameError::TrailingBytes`]) em vez de serem devolvidos ao stream.
pub fn split_frame_exact(buf: &[u8]) -> Result<(Header, usize), FrameError> {
    let (header, declared) = split_frame(buf)?;
    if buf.len() != declared {
        return Err(FrameError::TrailingBytes {
            declared,
            got: buf.len(),
        });
    }
    Ok((header, declared))
}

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
    use crate::modelo::opcode::Opcode;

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

    fn sample() -> Header {
        Header {
            size: 20,
            key_word: 42,
            checksum: 0xAB,
            message_type: 525,
            id: 7,
            client_tick: 1_234_567,
        }
    }

    #[test]
    fn split_frame_reports_incomplete_frame() {
        let mut buf = [0u8; HEADER_SIZE];
        sample()
            .encode(&mut buf)
            .expect("cabeçalho cabe em 12 bytes");
        assert_eq!(
            split_frame(&buf),
            Err(FrameError::FrameIncomplete {
                declared: 20,
                available: HEADER_SIZE
            })
        );
    }

    #[test]
    fn split_frame_returns_declared_length() {
        let mut buf = [0u8; 20];
        sample().encode(&mut buf).expect("cabeçalho");
        let (decoded, len) = split_frame(&buf).expect("frame completo");
        assert_eq!(decoded, sample());
        assert_eq!(len, 20);
    }

    #[test]
    fn split_frame_rejects_short_buffer() {
        assert_eq!(
            split_frame(&[0u8; 11]),
            Err(FrameError::BufferTooShort {
                needed: HEADER_SIZE,
                got: 11
            })
        );
    }

    #[test]
    fn split_frame_exact_accepts_only_the_declared_frame() {
        let mut exact = [0u8; 20];
        sample().encode(&mut exact).expect("cabeçalho");
        assert_eq!(split_frame_exact(&exact), Ok((sample(), 20)));

        let mut trailing = vec![0u8; 21];
        sample().encode(&mut trailing).expect("cabeçalho");
        assert_eq!(
            split_frame_exact(&trailing),
            Err(FrameError::TrailingBytes {
                declared: 20,
                got: 21
            })
        );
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
