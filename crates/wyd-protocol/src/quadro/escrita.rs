//! Escrita de um quadro CPSock completo (cabeçalho + corpo).
//!
//! A ofuscação e o checksum continuam no codec; aqui só se monta o quadro em
//! claro e se valida que `Size` fecha com o corpo entregue.

use crate::modelo::limites::HEADER_SIZE;
use crate::modelo::Header;
use crate::quadro::validacao::{validate_size, FrameError};

/// Escreve um quadro completo em `out` e devolve o total de bytes escritos.
///
/// O `Size` do cabeçalho precisa ser igual a [`HEADER_SIZE`] mais o tamanho do
/// corpo. `out` precisa ter ao menos esse total; caso contrário devolve
/// [`FrameError::BufferTooShort`]. Em erro, `out` não é alterado. O corpo não
/// é ofuscado.
pub fn write_frame(header: &Header, body: &[u8], out: &mut [u8]) -> Result<usize, FrameError> {
    let declared = validate_size(header.size)?;
    let actual = HEADER_SIZE + body.len();
    if declared != actual {
        return Err(FrameError::SizeMismatch { declared, actual });
    }
    if out.len() < actual {
        return Err(FrameError::BufferTooShort {
            needed: actual,
            got: out.len(),
        });
    }
    header
        .encode(&mut out[..HEADER_SIZE])
        .map_err(|_| FrameError::BufferTooShort {
            needed: HEADER_SIZE,
            got: out.len(),
        })?;
    out[HEADER_SIZE..actual].copy_from_slice(body);
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::opcode::Opcode;
    use crate::modelo::MAX_MESSAGE_SIZE;

    fn header(size: u16) -> Header {
        Header {
            size,
            key_word: 42,
            checksum: 0xAB,
            message_type: Opcode::Action.wire(),
            id: 7,
            client_tick: 1_234_567,
        }
    }

    #[test]
    fn write_frame_writes_header_and_body_byte_exact() {
        let header = header(20);
        let body = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let mut out = [0xFFu8; 20];
        assert_eq!(write_frame(&header, &body, &mut out), Ok(20));
        assert_eq!(Header::decode(&out).expect("cabeçalho"), header);
        assert_eq!(&out[HEADER_SIZE..], &body);
    }

    #[test]
    fn write_frame_accepts_max_size_and_rejects_contract_violations() {
        let body = vec![9u8; MAX_MESSAGE_SIZE - HEADER_SIZE];
        let mut out = vec![0u8; MAX_MESSAGE_SIZE];
        assert_eq!(
            write_frame(&header(MAX_MESSAGE_SIZE as u16), &body, &mut out),
            Ok(MAX_MESSAGE_SIZE)
        );

        let original = out.clone();
        assert_eq!(
            write_frame(&header(20), &body[..3], &mut out),
            Err(FrameError::SizeMismatch {
                declared: 20,
                actual: 15
            })
        );
        assert_eq!(out, original, "erro de contrato não altera a saída");

        let mut pequeno = [0u8; 19];
        let corpo = [1u8; 8];
        assert_eq!(
            write_frame(&header(20), &corpo, &mut pequeno),
            Err(FrameError::BufferTooShort {
                needed: 20,
                got: 19
            })
        );
        assert_eq!(pequeno, [0u8; 19], "buffer curto não é alterado");

        for (size, erro) in [
            (11, FrameError::SizeOutOfRange { size: 11 }),
            (8193, FrameError::SizeOutOfRange { size: 8193 }),
        ] {
            assert_eq!(write_frame(&header(size), &[], &mut pequeno), Err(erro));
        }
    }
}
