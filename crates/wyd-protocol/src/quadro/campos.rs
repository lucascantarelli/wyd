//! Contrato comum de campos e strings de payload fixo.
//!
//! Infraestrutura usada pelos payloads e pela validação do quadro: erro tipado,
//! leitura/escrita little-endian, string `char[N]` e a macro de layout fixo.

use core::fmt;

use crate::modelo::opcode::Opcode;
use crate::modelo::Header;
use crate::ProtocolError;

/// Erros de payload — nenhum caminho de parse causa panic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadError {
    /// Buffer não tem exatamente o tamanho de fio do pacote.
    BadLength {
        /// Tamanho que o layout exige.
        expected: usize,
        /// Tamanho recebido no buffer.
        got: usize,
    },
    /// Opcode conhecido mas sem layout documentado (UNVERIFIED, CLIENT-02).
    Unported {
        /// Opcode sem layout portado.
        opcode: Opcode,
    },
    /// Cabeçalho de um opcode diferente do tipo que está sendo decodificado.
    WrongOpcode {
        /// Opcode que o tipo espera.
        expected: Opcode,
        /// Valor de `HEADER.Type` recebido.
        got: u16,
    },
    /// String maior que o campo `char[N]` de destino.
    StringTooLong {
        /// Capacidade do campo de destino.
        max: usize,
        /// Tamanho da string recebida.
        got: usize,
    },
}

impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLength { expected, got } => {
                write!(
                    f,
                    "tamanho de pacote inválido: esperado {expected}, recebido {got}"
                )
            }
            Self::Unported { opcode } => {
                write!(f, "opcode sem layout documentado: {}", opcode.const_name())
            }
            Self::WrongOpcode { expected, got } => {
                write!(
                    f,
                    "opcode divergente: esperado {}, recebido {got:#06x}",
                    expected.const_name()
                )
            }
            Self::StringTooLong { max, got } => {
                write!(f, "string de {got} bytes não cabe no campo de {max}")
            }
        }
    }
}

impl std::error::Error for PayloadError {}

/// Confere o tamanho exato do frame antes de ler ou escrever.
pub(crate) fn check_len(expected: usize, got: usize) -> Result<(), PayloadError> {
    if expected == got {
        Ok(())
    } else {
        Err(PayloadError::BadLength { expected, got })
    }
}

/// Contrato de um payload de tamanho fixo.
pub trait WirePayload: Sized {
    /// Opcode correspondente na tabela gerada.
    const OPCODE: Opcode;
    /// Tamanho total do pacote (cabeçalho + corpo).
    const WIRE_LEN: usize;

    /// Decodifica o pacote inteiro (com `HEADER`), validando o tamanho.
    fn decode(packet: &[u8]) -> Result<Self, PayloadError>;

    /// Escreve apenas o corpo em `packet` (o `HEADER` já deve estar lá).
    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError>;

    /// Decodifica exigindo que o `HEADER` seja do opcode e do tamanho de `Self`.
    ///
    /// `Self::decode` valida apenas o tamanho do buffer; um chamador que recebe
    /// o frame de outro opcode precisa deste gate para não interpretar o corpo
    /// errado. O cabeçalho deve estar claro (já desofuscado).
    fn decode_checked(packet: &[u8]) -> Result<Self, ProtocolError> {
        let header = Header::decode_checked(packet)?;
        if header.message_type != Self::OPCODE.wire() {
            return Err(PayloadError::WrongOpcode {
                expected: Self::OPCODE,
                got: header.message_type,
            }
            .into());
        }
        if usize::from(header.size) != Self::WIRE_LEN {
            return Err(PayloadError::BadLength {
                expected: Self::WIRE_LEN,
                got: usize::from(header.size),
            }
            .into());
        }
        Self::decode(packet).map_err(ProtocolError::from)
    }
}

/// Leitura/escrita little-endian de um campo do pacote.
///
/// `read` só é chamado depois de [`check_len`] confirmar o tamanho do pacote, e
/// todo offset é menor que o tamanho declarado — logo não há acesso fora do buffer.
pub trait WireField: Sized {
    /// Tamanho do campo em bytes.
    const LEN: usize;
    /// Lê o campo em `off`.
    fn read(buf: &[u8], off: usize) -> Self;
    /// Escreve o campo em `off`.
    fn write(self, buf: &mut [u8], off: usize);
}

macro_rules! wire_scalar {
    ($ty:ty, $len:expr) => {
        impl WireField for $ty {
            const LEN: usize = $len;

            fn read(buf: &[u8], off: usize) -> Self {
                let mut raw = [0u8; $len];
                raw.copy_from_slice(&buf[off..off + $len]);
                <$ty>::from_le_bytes(raw)
            }

            fn write(self, buf: &mut [u8], off: usize) {
                buf[off..off + $len].copy_from_slice(&self.to_le_bytes());
            }
        }
    };
}

wire_scalar!(u8, 1);
wire_scalar!(i16, 2);
wire_scalar!(u16, 2);
wire_scalar!(i32, 4);
wire_scalar!(u32, 4);
wire_scalar!(i64, 8);

impl<const N: usize> WireField for [u8; N] {
    const LEN: usize = N;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0u8; N];
        raw.copy_from_slice(&buf[off..off + N]);
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        buf[off..off + N].copy_from_slice(&self);
    }
}

impl<const N: usize> WireField for [u16; N] {
    const LEN: usize = N * 2;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0u16; N];
        for (index, slot) in raw.iter_mut().enumerate() {
            *slot = u16::read(buf, off + index * 2);
        }
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        for (index, value) in self.iter().enumerate() {
            u16::write(*value, buf, off + index * 2);
        }
    }
}

impl<const N: usize> WireField for [i32; N] {
    const LEN: usize = N * 4;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0i32; N];
        for (index, slot) in raw.iter_mut().enumerate() {
            *slot = i32::read(buf, off + index * 4);
        }
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        for (index, value) in self.iter().enumerate() {
            i32::write(*value, buf, off + index * 4);
        }
    }
}

/// Recorte de um `char[N]` até o primeiro `NUL` (o protocolo não é UTF-8).
#[must_use]
pub fn nul_trimmed(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|byte| *byte == 0) {
        Some(end) => &bytes[..end],
        None => bytes,
    }
}

/// Escreve uma string de tamanho fixo, com padding NUL, sem cópia parcial.
///
/// O destino é zerado somente depois de a string caber; em erro ele fica
/// intacto. O protocolo é byte cru: nenhum UTF-8 é assumido ou validado.
pub fn write_fixed_string(out: &mut [u8], value: &[u8]) -> Result<(), PayloadError> {
    if value.len() > out.len() {
        return Err(PayloadError::StringTooLong {
            max: out.len(),
            got: value.len(),
        });
    }
    out.fill(0);
    out[..value.len()].copy_from_slice(value);
    Ok(())
}

/// Monta um `char[N]` já com padding NUL.
pub fn fixed_string<const N: usize>(value: &[u8]) -> Result<[u8; N], PayloadError> {
    let mut out = [0u8; N];
    write_fixed_string(&mut out, value)?;
    Ok(out)
}

/// Declara um payload de tamanho fixo com offsets explícitos do protocolo.
macro_rules! wire_payload {
    ($name:ident, $opcode:ident, $len:expr, [$(($off:expr, $field:ident, $ty:ty)),* $(,)?]) => {
        #[doc = concat!("Payload de fio do opcode `", stringify!($opcode), "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name {
            $(
                #[doc = concat!("Campo `", stringify!($field), "` no offset ", $off, ".")]
                pub $field: $ty,
            )*
        }

        impl $crate::quadro::campos::WirePayload for $name {
            const OPCODE: $crate::modelo::opcode::Opcode =
                $crate::modelo::opcode::Opcode::$opcode;
            const WIRE_LEN: usize = $len;

            fn decode(packet: &[u8]) -> Result<Self, $crate::quadro::campos::PayloadError> {
                $crate::quadro::campos::check_len(Self::WIRE_LEN, packet.len())?;
                Ok(Self {
                    $($field: <$ty as $crate::quadro::campos::WireField>::read(packet, $off),)*
                })
            }

            fn encode_into(
                &self,
                packet: &mut [u8],
            ) -> Result<(), $crate::quadro::campos::PayloadError> {
                $crate::quadro::campos::check_len(Self::WIRE_LEN, packet.len())?;
                $(<$ty as $crate::quadro::campos::WireField>::write(
                    self.$field, packet, $off
                );)*
                Ok(())
            }
        }
    };
}

pub(crate) use wire_payload;
