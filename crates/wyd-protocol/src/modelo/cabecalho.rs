//! `HEADER` de 12 bytes do CPSock e o enquadramento por `Size`.
//!
//! Layout canônico (little-endian, sem padding), medido do CPSock. Os offsets
//! são provados por teste de `repr(C)`; o golden de captura do handshake ainda
//! não existe (`LPRT-03`).
//!
//! | offset | campo | tipo |
//! |---:|---|---|
//! | 0 | `Size` | u16 |
//! | 2 | `KeyWord` | u8 |
//! | 3 | `CheckSum` | u8 |
//! | 4 | `Type` | u16 |
//! | 6 | `ID` | u16 |
//! | 8 | `ClientTick` | u32 |

use core::fmt;

use super::limites::{HEADER_SIZE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};

/// Tick interno que o cliente nunca deve usar (`Basedef.h:232`).
pub const SKIPCHECKTICK: u32 = 235_543_242;
/// Versão declarada em `Basedef.h:102` — **constante histórica** do build de referência.
///
/// Não é critério de aceitação: o gate do login usa [`PROTOCOL_VERSION`], a versão
/// medida no cliente oficial de `client/` (`docs/arquitetura/adr/0020-versao-de-cliente-no-login.md`).
///
/// [`PROTOCOL_VERSION`]: crate::PROTOCOL_VERSION
pub const APP_VERSION: i32 = 7640;

/// Erros de cabeçalho/enquadramento — nunca panic em bytes de rede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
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
}

impl fmt::Display for HeaderError {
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
        }
    }
}

impl std::error::Error for HeaderError {}

/// Cabeçalho de 12 bytes comum a todo pacote CPSock.
///
/// `repr(C)` fixa o layout na ordem declarada (sem reordenação do compilador);
/// os offsets de fio são provados por teste (`repr_c_matches_wire_offsets`).
/// O parse continua por leitura explícita little-endian (sem `unsafe`, sem
/// dependência externa) — veja a decisão na issue CLIENT-02.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Header {
    /// Tamanho total do pacote, incluindo o próprio `HEADER`.
    pub size: u16,
    /// Índice (0–255) na tabela `pKeyWord` usado na ofuscação.
    pub key_word: u8,
    /// Checksum aditivo de 1 byte do payload.
    pub checksum: u8,
    /// `Type` já com os bits de direção (`Opcode::wire()`).
    pub message_type: u16,
    /// Índice de conexão/jogador (`pUser[]`).
    pub id: u16,
    /// Timestamp/tick do cliente.
    pub client_tick: u32,
}

impl Header {
    /// Lê o `HEADER` do início do buffer; não valida `Size` (use [`Self::frame_len`]).
    pub fn decode(buf: &[u8]) -> Result<Self, HeaderError> {
        if buf.len() < HEADER_SIZE {
            return Err(HeaderError::BufferTooShort {
                needed: HEADER_SIZE,
                got: buf.len(),
            });
        }
        Ok(Self {
            size: u16::from_le_bytes([buf[0], buf[1]]),
            key_word: buf[2],
            checksum: buf[3],
            message_type: u16::from_le_bytes([buf[4], buf[5]]),
            id: u16::from_le_bytes([buf[6], buf[7]]),
            client_tick: u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
        })
    }

    /// Escreve o `HEADER` no início de `out` (exige ao menos [`HEADER_SIZE`] bytes).
    pub fn encode(&self, out: &mut [u8]) -> Result<(), HeaderError> {
        if out.len() < HEADER_SIZE {
            return Err(HeaderError::BufferTooShort {
                needed: HEADER_SIZE,
                got: out.len(),
            });
        }
        out[0..2].copy_from_slice(&self.size.to_le_bytes());
        out[2] = self.key_word;
        out[3] = self.checksum;
        out[4..6].copy_from_slice(&self.message_type.to_le_bytes());
        out[6..8].copy_from_slice(&self.id.to_le_bytes());
        out[8..12].copy_from_slice(&self.client_tick.to_le_bytes());
        Ok(())
    }

    /// Tamanho validado do frame declarado por este cabeçalho.
    pub fn frame_len(&self) -> Result<usize, HeaderError> {
        super::limites::tamanho_valido(self.size).ok_or(HeaderError::SizeOutOfRange {
            size: self.size as usize,
        })
    }

    /// Lê o cabeçalho e valida o `Size` contra o buffer disponível.
    ///
    /// O `Size` precisa estar em `[HEADER_SIZE, MAX_MESSAGE_SIZE]` e o buffer
    /// precisa cobrir o frame declarado; caso contrário devolve
    /// [`HeaderError::SizeOutOfRange`] ou [`HeaderError::FrameIncomplete`].
    /// Bytes excedentes continuam permitidos — use `split_frame_exact` quando
    /// o consumidor exigir um frame único.
    pub fn decode_checked(buf: &[u8]) -> Result<Self, HeaderError> {
        let header = Self::decode(buf)?;
        let declared = header.frame_len()?;
        if buf.len() < declared {
            return Err(HeaderError::FrameIncomplete {
                declared,
                available: buf.len(),
            });
        }
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Header {
        Header {
            size: 116,
            key_word: 42,
            checksum: 0xAB,
            message_type: 525,
            id: 7,
            client_tick: 1_234_567,
        }
    }

    #[test]
    fn header_round_trip_is_byte_exact() {
        let header = sample();
        let mut buf = [0u8; HEADER_SIZE];
        header.encode(&mut buf).expect("buffer de 12 bytes");
        assert_eq!(&buf[0..2], &116u16.to_le_bytes());
        assert_eq!(buf[2], 42);
        assert_eq!(buf[3], 0xAB);
        assert_eq!(&buf[4..6], &525u16.to_le_bytes());
        assert_eq!(&buf[6..8], &7u16.to_le_bytes());
        assert_eq!(Header::decode(&buf).expect("cabeçalho válido"), header);
    }

    #[test]
    fn header_rejects_short_buffer() {
        let err = Header::decode(&[0u8; 11]).expect_err("11 bytes não é HEADER");
        assert_eq!(
            err,
            HeaderError::BufferTooShort {
                needed: HEADER_SIZE,
                got: 11
            }
        );
        let mut out = [0u8; 4];
        assert_eq!(
            sample().encode(&mut out),
            Err(HeaderError::BufferTooShort {
                needed: HEADER_SIZE,
                got: 4,
            })
        );
    }

    #[test]
    fn repr_c_matches_wire_offsets() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<Header>(), HEADER_SIZE);
        assert_eq!(offset_of!(Header, size), 0);
        assert_eq!(offset_of!(Header, key_word), 2);
        assert_eq!(offset_of!(Header, checksum), 3);
        assert_eq!(offset_of!(Header, message_type), 4);
        assert_eq!(offset_of!(Header, id), 6);
        assert_eq!(offset_of!(Header, client_tick), 8);
    }

    #[test]
    fn frame_len_delegates_to_frame_validation() {
        assert_eq!(sample().frame_len(), Ok(116));
        assert_eq!(
            Header {
                size: 8192,
                ..sample()
            }
            .frame_len(),
            Ok(8192)
        );
        for size in [11, 8193] {
            assert_eq!(
                Header { size, ..sample() }.frame_len(),
                Err(HeaderError::SizeOutOfRange {
                    size: usize::from(size)
                })
            );
        }
    }

    #[test]
    fn decode_checked_rejects_incomplete_frame_and_bad_size() {
        let mut full = vec![0u8; 116];
        sample().encode(&mut full).expect("cabeçalho");
        assert_eq!(Header::decode_checked(&full), Ok(sample()));
        assert_eq!(
            Header::decode_checked(&full[..12]),
            Err(HeaderError::FrameIncomplete {
                declared: 116,
                available: 12
            })
        );

        let mut bad = [0u8; 12];
        Header {
            size: 11,
            ..sample()
        }
        .encode(&mut bad)
        .expect("cabeçalho");
        assert_eq!(
            Header::decode_checked(&bad),
            Err(HeaderError::SizeOutOfRange { size: 11 })
        );
    }
}
