//! `MSG_STANDARDPARM` (16 B) compartilhado por `_MSG_ReqTeleport` e `_MSG_ChangeCity`.

use crate::quadro::validacao::wire_payload;

wire_payload!(ReqTeleport, ReqTeleport, 16, [(12, parm, i32)]);
wire_payload!(ChangeCity, ChangeCity, 16, [(12, parm, i32)]);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;
    use crate::modelo::opcode::Opcode;
    use crate::quadro::validacao::{PayloadError, WirePayload};
    use crate::wire::header::{Header, HEADER_SIZE};

    fn frame<T: WirePayload>(valor: T) -> Vec<u8> {
        let mut frame = vec![0u8; T::WIRE_LEN];
        Header {
            size: T::WIRE_LEN as u16,
            key_word: 0,
            checksum: 0,
            message_type: T::OPCODE.wire(),
            id: 1,
            client_tick: 0,
        }
        .encode(&mut frame)
        .expect("cabeçalho");
        valor.encode_into(&mut frame).expect("corpo");
        frame
    }

    #[test]
    fn standard_parm_round_trip_preserva_parm() {
        let req = round_trip(ReqTeleport { parm: 0x0102_0304 });
        assert_eq!(req.parm, 0x0102_0304);
        assert_eq!(req.parm.to_le_bytes(), [4, 3, 2, 1]);
        let city = round_trip(ChangeCity { parm: 0 });
        assert_eq!(city.parm, 0);
    }

    #[test]
    fn standard_parm_aceita_16_e_recusa_15_e_17() {
        for (opcode, frame) in [
            (Opcode::ReqTeleport, frame(ReqTeleport { parm: 7 })),
            (Opcode::ChangeCity, frame(ChangeCity { parm: 0 })),
        ] {
            assert_eq!(frame.len(), 16);
            assert_eq!(opcode.wire(), u16::from_le_bytes([frame[4], frame[5]]));
            match opcode {
                Opcode::ReqTeleport => {
                    assert_eq!(
                        ReqTeleport::decode_checked(&frame)
                            .expect("16 B aceito")
                            .parm,
                        7
                    );
                    assert!(matches!(
                        ReqTeleport::decode(&frame[..15]),
                        Err(PayloadError::BadLength {
                            expected: 16,
                            got: 15
                        })
                    ));
                    assert!(matches!(
                        ReqTeleport::decode(&[frame.clone(), vec![0]].concat()),
                        Err(PayloadError::BadLength {
                            expected: 16,
                            got: 17
                        })
                    ));
                }
                Opcode::ChangeCity => {
                    assert_eq!(
                        ChangeCity::decode_checked(&frame)
                            .expect("16 B aceito")
                            .parm,
                        0
                    );
                    assert!(matches!(
                        ChangeCity::decode(&frame[..15]),
                        Err(PayloadError::BadLength {
                            expected: 16,
                            got: 15
                        })
                    ));
                    assert!(matches!(
                        ChangeCity::decode(&[frame.clone(), vec![0]].concat()),
                        Err(PayloadError::BadLength {
                            expected: 16,
                            got: 17
                        })
                    ));
                }
                _ => unreachable!("apenas os dois opcodes do laço"),
            }
            assert_eq!(Header::decode(&frame).expect("cabeçalho").size as usize, 16);
            assert_eq!(HEADER_SIZE, 12);
        }
    }
}
