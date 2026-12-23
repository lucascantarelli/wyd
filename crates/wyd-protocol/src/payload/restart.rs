//! `_MSG_Restart` (`0x0289`): retorno à cidade pedido pelo cliente.
//!
//! O frame capturado no cliente 7662 (sessão `restart-d4-140110`, 2026-12-23) é um
//! `MSG_STANDARD` **header-only** de 12 B: `Size=12`, `Type=0x0289`, `ID=client_id` da
//! sessão e `ClientTick` do cliente; não há corpo. O servidor responde com `_MSG_Action`
//! `Effect=1` para o spawn da cidade de retorno.

use crate::modelo::opcode::Opcode;
use crate::quadro::validacao::{check_len, PayloadError, WirePayload};

/// Corpo vazio de `_MSG_Restart` (`0x0289`), pacote `MSG_STANDARD` de 12 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Restart;

impl WirePayload for Restart {
    const OPCODE: Opcode = Opcode::Restart;
    const WIRE_LEN: usize = 12;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        Ok(Self)
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())
    }
}

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;

    #[test]
    fn restart_e_header_only_de_12_bytes_com_opcode_0289() {
        assert_eq!(Restart::WIRE_LEN, 12);
        assert_eq!(Restart::OPCODE.wire(), 0x0289);
        assert_eq!(Restart::OPCODE.const_name(), "_MSG_Restart");
        assert_eq!(round_trip(Restart), Restart);
        for len in [0usize, 11, 13, 16, 8192] {
            assert!(matches!(
                Restart::decode(&vec![0u8; len]),
                Err(PayloadError::BadLength { .. })
            ));
        }
        let mut packet = vec![0u8; Restart::WIRE_LEN];
        crate::modelo::Header {
            size: Restart::WIRE_LEN as u16,
            key_word: 7,
            checksum: 0,
            message_type: Opcode::Restart.wire(),
            id: 329,
            client_tick: 28_583,
        }
        .encode(&mut packet)
        .expect("cabeçalho Restart");
        assert_eq!(
            Restart::decode_checked(&packet).expect("Restart válido"),
            Restart
        );
        packet[4..6].copy_from_slice(&Opcode::ChangeCity.wire().to_le_bytes());
        assert!(matches!(
            Restart::decode_checked(&packet),
            Err(crate::ProtocolError::Payload(PayloadError::WrongOpcode {
                expected: Opcode::Restart,
                got: 0x0291
            }))
        ));
    }
}
