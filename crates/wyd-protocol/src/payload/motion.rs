//! `_MSG_Motion` (`0x036a`, S→C): efeito ou animação de uma entidade.
//!
//! Layout de 20 B da referência OpenWYD (`MSG_Motion`, `EncodeMotion`): `Motion@12`
//! (u16), `Parm@14` (u16) e `NotUsed@16` (i32). No level-up o legado envia
//! `Motion=14`, `Parm=3`; o cliente 7662 segue `H` até a captura do handler novo.

use crate::quadro::validacao::wire_payload;

wire_payload!(
    Motion,
    Motion,
    20,
    [(12, motion, u16), (14, parm, u16), (16, not_used, i32)]
);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;
    use crate::quadro::validacao::WirePayload;

    #[test]
    fn motion_level_up_round_trip_usa_14_3_e_nao_usa_o_quarto_byte() {
        let motion = Motion {
            motion: 14,
            parm: 3,
            not_used: 0,
        };
        assert_eq!(Motion::WIRE_LEN, 20);
        assert_eq!(Motion::OPCODE.wire(), 0x036a);
        assert_eq!(round_trip(motion), motion);
        let mut cru = vec![0u8; Motion::WIRE_LEN];
        motion.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..14], &14u16.to_le_bytes());
        assert_eq!(&cru[14..16], &3u16.to_le_bytes());
        assert_eq!(&cru[16..20], &0i32.to_le_bytes());
    }
}
