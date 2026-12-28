//! `_MSG_SetHpMp` (`0x0181`, S→C): HP/MP atuais e alvos de pedido (`ReqHp`/`ReqMp`).
//!
//! Layout de 28 B (corpo de 16 B) extraído da referência OpenWYD: `MSG_SetHpMp`
//! (`Basedef.h:2024-2034`: `Hp@12`, `Mp@16`, `ReqHp@20`, `ReqMp@24`, `int` i32 LE) e
//! `SendSetHpMp` (`SendFunc.cpp:1722-1752`; `HEADER.ID = conn`, `Hp`/`Mp` do
//! `CurrentScore`, `ReqHp`/`ReqMp` depois de `SetReqHp`/`SetReqMp`); o porte Go
//! (`internal/protocol/score.go:103-116`) fixa 28 B e os mesmos offsets. `H`: layout,
//! valores e ordem no cliente 7662 aguardam a captura; a validação do respawn lê a
//! captura por `tests/integracao/captura_restart.rs`.

use crate::quadro::validacao::wire_payload;

wire_payload!(
    SetHpMp,
    SetHpMp,
    28,
    [
        (12, hp, i32),
        (16, mp, i32),
        (20, req_hp, i32),
        (24, req_mp, i32),
    ]
);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;
    use crate::quadro::campos::WirePayload;

    #[test]
    fn set_hp_mp_round_trip_e_offsets() {
        let hpmp = SetHpMp {
            hp: 2,
            mp: 2050,
            req_hp: 2,
            req_mp: 2050,
        };
        assert_eq!(SetHpMp::WIRE_LEN, 28);
        assert_eq!(round_trip(hpmp), hpmp);
        let mut cru = vec![0u8; SetHpMp::WIRE_LEN];
        hpmp.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..16], &2i32.to_le_bytes());
        assert_eq!(&cru[16..20], &2050i32.to_le_bytes());
        assert_eq!(&cru[20..24], &2i32.to_le_bytes());
        assert_eq!(&cru[24..28], &2050i32.to_le_bytes());
    }
}
