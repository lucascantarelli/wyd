//! Erro único do crate: uma variante por fronteira.
//!
//! Os erros específicos continuam nos seus módulos; aqui há conversão `From`
//! para quem prefere tratar tudo como [`ProtocolError`].

use core::fmt;

use crate::codec::ofuscacao::TransformError;
use crate::modelo::HeaderError;
use crate::quadro::validacao::{FrameError, PayloadError};

/// Erro único do `wyd-protocol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolError {
    /// Falha no cabeçalho de 12 bytes.
    Header(HeaderError),
    /// Falha no enquadramento por `Size`.
    Frame(FrameError),
    /// Falha na transformação/ofuscação.
    Transform(TransformError),
    /// Falha no layout de um payload.
    Payload(PayloadError),
}

/// O que o chamador pode fazer depois de um [`ProtocolError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    /// Ainda faltam bytes ou o layout não é suportado; o stream pode continuar.
    Recoverable,
    /// O frame viola o contrato; continuar a leitura não é seguro.
    Fatal,
}

impl ProtocolError {
    /// Classifica o erro para a política de leitura do chamador.
    ///
    /// Buffer curto/incompleto e layout não portado são recuperáveis. Tamanho
    /// fora da faixa, opcode desconhecido, bytes excedentes, checksum divergente
    /// e corpo com tamanho/opcode errado são fatais para o frame corrente.
    #[must_use]
    pub const fn class(&self) -> ErrorClass {
        match self {
            Self::Header(
                HeaderError::BufferTooShort { .. } | HeaderError::FrameIncomplete { .. },
            ) => ErrorClass::Recoverable,
            Self::Frame(FrameError::BufferTooShort { .. } | FrameError::FrameIncomplete { .. }) => {
                ErrorClass::Recoverable
            }
            Self::Transform(TransformError::BufferTooShort { .. }) => ErrorClass::Recoverable,
            Self::Payload(PayloadError::Unported { .. }) => ErrorClass::Recoverable,
            _ => ErrorClass::Fatal,
        }
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Header(e) => write!(f, "cabeçalho: {e}"),
            Self::Frame(e) => write!(f, "enquadramento: {e}"),
            Self::Transform(e) => write!(f, "transformação: {e}"),
            Self::Payload(e) => write!(f, "payload: {e}"),
        }
    }
}

impl std::error::Error for ProtocolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Header(e) => Some(e),
            Self::Frame(e) => Some(e),
            Self::Transform(e) => Some(e),
            Self::Payload(e) => Some(e),
        }
    }
}

impl From<HeaderError> for ProtocolError {
    fn from(e: HeaderError) -> Self {
        Self::Header(e)
    }
}

impl From<FrameError> for ProtocolError {
    fn from(e: FrameError) -> Self {
        Self::Frame(e)
    }
}

impl From<TransformError> for ProtocolError {
    fn from(e: TransformError) -> Self {
        Self::Transform(e)
    }
}

impl From<PayloadError> for ProtocolError {
    fn from(e: PayloadError) -> Self {
        Self::Payload(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_boundary_converts_into_protocol_error() {
        let h: ProtocolError = HeaderError::SizeOutOfRange { size: 11 }.into();
        assert!(matches!(h, ProtocolError::Header(_)));
        let f: ProtocolError = FrameError::SizeOutOfRange { size: 11 }.into();
        assert!(matches!(f, ProtocolError::Frame(_)));
        let t: ProtocolError = TransformError::InvalidSize { size: 11 }.into();
        assert!(matches!(t, ProtocolError::Transform(_)));
        let p: ProtocolError = PayloadError::BadLength {
            expected: 116,
            got: 11,
        }
        .into();
        assert!(matches!(p, ProtocolError::Payload(_)));
        assert!(format!("{h}").contains("cabeçalho"));
    }

    #[test]
    fn class_separates_incomplete_from_contract_violations() {
        assert_eq!(
            ProtocolError::Header(HeaderError::BufferTooShort { needed: 12, got: 5 }).class(),
            ErrorClass::Recoverable
        );
        assert_eq!(
            ProtocolError::Frame(FrameError::FrameIncomplete {
                declared: 20,
                available: 12
            })
            .class(),
            ErrorClass::Recoverable
        );
        assert_eq!(
            ProtocolError::Payload(PayloadError::Unported {
                opcode: crate::Opcode::Trade
            })
            .class(),
            ErrorClass::Recoverable
        );
        assert_eq!(
            ProtocolError::Frame(FrameError::UnknownOpcode { value: 0xFFFF }).class(),
            ErrorClass::Fatal
        );
        assert_eq!(
            ProtocolError::Frame(FrameError::TrailingBytes {
                declared: 20,
                got: 21
            })
            .class(),
            ErrorClass::Fatal
        );
        assert_eq!(
            ProtocolError::Frame(FrameError::SizeMismatch {
                declared: 20,
                actual: 16
            })
            .class(),
            ErrorClass::Fatal
        );
        assert_eq!(
            ProtocolError::Payload(PayloadError::StringTooLong { max: 16, got: 17 }).class(),
            ErrorClass::Fatal
        );
    }
}
