//! Validação de quadro e contrato de payload.
//!
//! Valida `Size`, resolve o opcode e expõe o contrato comum de payload vindo de
//! [`super::campos`]. A leitura dos bytes fica em [`super::leitura`].

use core::fmt;

use super::leitura::{split_frame, split_frame_exact};
use crate::modelo::limites::{tamanho_valido, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
use crate::modelo::opcode::Opcode;
use crate::modelo::Header;
use crate::ProtocolError;

pub(crate) use super::campos::{check_len, wire_payload};
pub use super::campos::{
    fixed_string, nul_trimmed, write_fixed_string, PayloadError, WireField, WirePayload,
};

/// Erros de enquadramento — nunca panic em bytes de rede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// Buffer menor que o `HEADER` de 12 bytes.
    BufferTooShort {
        /// Bytes necessários para ler o cabeçalho.
        needed: usize,
        /// Bytes disponíveis no buffer.
        got: usize,
    },
    /// `Size` fora de `[12, 8192]`.
    SizeOutOfRange {
        /// Tamanho declarado no cabeçalho.
        size: usize,
    },
    /// O frame declarado ainda não chegou inteiro.
    FrameIncomplete {
        /// Tamanho declarado no cabeçalho.
        declared: usize,
        /// Bytes já disponíveis no buffer.
        available: usize,
    },
    /// `Type` sem constante conhecida em `Basedef.h`.
    UnknownOpcode {
        /// Valor de `HEADER.Type` sem opcode correspondente.
        value: u16,
    },
    /// Buffer contém o frame declarado e mais bytes depois dele.
    TrailingBytes {
        /// Tamanho declarado no cabeçalho.
        declared: usize,
        /// Bytes totais entregues no buffer.
        got: usize,
    },
    /// `Size` do cabeçalho diverge do total de bytes a escrever.
    SizeMismatch {
        /// Tamanho declarado no cabeçalho.
        declared: usize,
        /// Tamanho real do quadro montado.
        actual: usize,
    },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooShort { needed, got } => {
                write!(f, "buffer curto: precisa de {needed} bytes, recebeu {got}")
            }
            Self::SizeOutOfRange { size } => {
                write!(
                    f,
                    "Size {size} fora da faixa [{MIN_MESSAGE_SIZE}, {MAX_MESSAGE_SIZE}]"
                )
            }
            Self::FrameIncomplete {
                declared,
                available,
            } => write!(
                f,
                "frame incompleto: declarado {declared} bytes, disponível {available}"
            ),
            Self::UnknownOpcode { value } => {
                write!(f, "opcode desconhecido: {value:#06x}")
            }
            Self::TrailingBytes { declared, got } => {
                write!(
                    f,
                    "bytes excedentes: frame declara {declared}, buffer tem {got}"
                )
            }
            Self::SizeMismatch { declared, actual } => {
                write!(
                    f,
                    "Size declarado {declared} diverge do quadro de {actual} bytes"
                )
            }
        }
    }
}

impl std::error::Error for FrameError {}

/// Valida `Size` contra `[HEADER_SIZE, MAX_MESSAGE_SIZE]` (`CPSock.cpp:397-406`).
pub fn validate_size(size: u16) -> Result<usize, FrameError> {
    tamanho_valido(size).ok_or(FrameError::SizeOutOfRange {
        size: usize::from(size),
    })
}

/// Frame com tamanho e opcode validados — porta de entrada de todo parse.
///
/// Ordem obrigatória tamanho → opcode → payload: só depois daqui o chamador
/// consulta [`crate::payload::declared_len`] e decodifica o corpo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidFrame {
    /// Cabeçalho já validado (buffer já desofuscado — ver abaixo).
    pub header: Header,
    /// Opcode resolvido na tabela gerada.
    pub opcode: Opcode,
}

/// Valida um buffer contra o pipeline tamanho → opcode, sem alocar.
///
/// Pré-condição: `buf` já passou por `decode_in_place` (`Type` trafega
/// ofuscado — o loop do CPSock vai de 4 até `Size`). Fluxo completo:
/// `split_frame` (corte, bytes selados) → `decode_in_place` → `inspect` →
/// `require_ported` → `T::decode`. Tudo é empréstimo do buffer de entrada
/// (parse zero-copy por empréstimo); o primeiro erro tipado interrompe antes
/// de qualquer parse de corpo.
pub fn inspect(buf: &[u8]) -> Result<ValidFrame, ProtocolError> {
    let (header, _) = split_frame(buf)?;
    frame_with_opcode(header)
}

/// Como [`inspect`], mas exige que `buf` seja **exatamente** um frame.
///
/// Use em consumidores de frame único; o caminho de stream deve continuar com
/// [`inspect`] e [`split_frame`], que aceitam bytes coalescidos.
pub fn inspect_exact(buf: &[u8]) -> Result<ValidFrame, ProtocolError> {
    let (header, _) = split_frame_exact(buf)?;
    frame_with_opcode(header)
}

fn frame_with_opcode(header: Header) -> Result<ValidFrame, ProtocolError> {
    let opcode = Opcode::from_wire(header.message_type).ok_or(FrameError::UnknownOpcode {
        value: header.message_type,
    })?;
    Ok(ValidFrame { header, opcode })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::HEADER_SIZE;

    #[test]
    fn size_bounds_follow_cpsock_limits() {
        assert_eq!(validate_size(12), Ok(12));
        assert_eq!(validate_size(8192), Ok(8192));
        assert!(validate_size(11).is_err());
        assert!(validate_size(8193).is_err());
        assert_eq!(
            validate_size(0),
            Err(FrameError::SizeOutOfRange { size: 0 })
        );
    }

    #[test]
    fn inspect_accepts_known_opcode_and_rejects_unknown() {
        // Buffer claro por construção (o teste de fio ofuscado vive em tests/).
        let mut buf = [0u8; HEADER_SIZE];
        Header {
            size: 12,
            key_word: 0,
            checksum: 0,
            message_type: 525,
            id: 1,
            client_tick: 7,
        }
        .encode(&mut buf)
        .expect("cabeçalho");
        let valid = inspect(&buf).expect("opcode conhecido");
        assert_eq!(valid.opcode, Opcode::AccountLogin);
        assert_eq!(valid.header.id, 1);

        buf[4..6].copy_from_slice(&0xFFFFu16.to_le_bytes());
        assert_eq!(
            inspect(&buf),
            Err(crate::ProtocolError::Frame(FrameError::UnknownOpcode {
                value: 0xFFFF
            }))
        );
    }

    #[test]
    fn inspect_exact_rejects_trailing_bytes_before_opcode() {
        let mut buf = [0u8; 20];
        Header {
            size: 20,
            key_word: 0,
            checksum: 0,
            message_type: Opcode::AccountLogin.wire(),
            id: 1,
            client_tick: 7,
        }
        .encode(&mut buf)
        .expect("cabeçalho");
        assert_eq!(
            inspect_exact(&buf).map(|frame| frame.opcode),
            Ok(Opcode::AccountLogin)
        );

        let mut trailing = buf.to_vec();
        trailing.push(0);
        assert_eq!(
            inspect_exact(&trailing),
            Err(crate::ProtocolError::Frame(FrameError::TrailingBytes {
                declared: 20,
                got: 21
            }))
        );
    }
}
