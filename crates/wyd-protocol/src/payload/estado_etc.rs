//! `_MSG_UpdateEtc` (`0x0337`, S→C): estado do personagem fora de `STRUCT_SCORE`.
//!
//! Layout natural-alinhado de `MSG_UpdateEtc` (`Basedef.h` v7662, 48 B): `Hold@12` (u32),
//! `Exp@16` (i64), `Learn@24` (i64), `ScoreBonus@32`, `SpecialBonus@34`, `SkillBonus@36`,
//! `Magic@38` (u16), `Coin@40` (i32) e 4 B de padding final. O legado envia o struct
//! completo (`SendFunc.cpp:SendEtc`); `HEADER.ID` é a conexão (`client_id`). `H`: layout
//! e ordem de envio aguardam captura 7662 (referência OpenWYD `EncodeUpdateEtc`); a
//! validação preparada em `crates/wyd-server/tests/integracao/captura_restart.rs` lê a
//! captura por `WYD_CAPTURE_RESTART`.

use crate::quadro::validacao::wire_payload;

wire_payload!(
    UpdateEtc,
    UpdateEtc,
    48,
    [
        (12, hold, u32),
        (16, exp, i64),
        (24, learn, i64),
        (32, score_bonus, u16),
        (34, special_bonus, u16),
        (36, skill_bonus, u16),
        (38, magic, u16),
        (40, coin, i32),
    ]
);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;
    use crate::quadro::campos::WirePayload;

    #[test]
    fn update_etc_round_trip_e_offsets() {
        let etc = UpdateEtc {
            hold: 0,
            exp: 6_250_000,
            learn: 65_535,
            score_bonus: 10,
            special_bonus: 20,
            skill_bonus: 30,
            magic: 1000,
            coin: 375_000,
        };
        assert_eq!(UpdateEtc::WIRE_LEN, 48);
        assert_eq!(round_trip(etc), etc);
        let mut cru = vec![0u8; UpdateEtc::WIRE_LEN];
        etc.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..16], &0u32.to_le_bytes());
        assert_eq!(&cru[16..24], &6_250_000i64.to_le_bytes());
        assert_eq!(&cru[24..32], &65_535i64.to_le_bytes());
        assert_eq!(&cru[32..34], &10u16.to_le_bytes());
        assert_eq!(&cru[34..36], &20u16.to_le_bytes());
        assert_eq!(&cru[36..38], &30u16.to_le_bytes());
        assert_eq!(&cru[38..40], &1000u16.to_le_bytes());
        assert_eq!(&cru[40..44], &375_000i32.to_le_bytes());
        assert_eq!(&cru[44..48], &[0u8; 4], "padding final zerado");
    }
}
