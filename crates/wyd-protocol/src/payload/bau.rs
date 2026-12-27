//! Payloads do baú da conta: `_MSG_UpdateCargoCoin`, `_MSG_Deposit` e `_MSG_Withdraw`.
//!
//! `UpdateCargoCoin` tem opcode e total de **57 B** (12 B de header + 45 B de corpo) da
//! referência OpenWYD (`UpdateCargoCoin`). O `Coin` fica no início do corpo (`@12`), `H`
//! até a captura 7662; os 41 B restantes do corpo ficam zerados. O legado envia com
//! `HEADER.ID` da conexão (`client_id`) ao abrir o baú (`merchant=2`) e depois de
//! depósito/saque.
//!
//! `Deposit` (`0x0388`, C→S) e `Withdraw` (`0x0387`, C→S) usam `MSG_STANDARDPARM`
//! (12 B de header + `int32 Parm` = **16 B**), `H` até a captura 7662: o `Parm` é a
//! quantia de ouro (`_MSG_Deposit.cpp`/`_MSG_Withdraw.cpp`; Go `StandardParm`).

use crate::quadro::validacao::{check_len, wire_payload, PayloadError, WireField, WirePayload};

/// Corpo de 57 B de `_MSG_UpdateCargoCoin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpdateCargoCoin {
    /// Moeda do baú da conta (`Coin@12`; `H` até a captura 7662).
    pub coin: i32,
}

impl WirePayload for UpdateCargoCoin {
    const OPCODE: crate::modelo::Opcode = crate::modelo::Opcode::UpdateCargoCoin;
    const WIRE_LEN: usize = 57;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        Ok(Self {
            coin: <i32 as WireField>::read(packet, 12),
        })
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        packet[12..Self::WIRE_LEN].fill(0);
        <i32 as WireField>::write(self.coin, packet, 12);
        Ok(())
    }
}

wire_payload!(Deposit, Deposit, 16, [(12, coin, i32)]);

wire_payload!(Withdraw, Withdraw, 16, [(12, coin, i32)]);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;

    #[test]
    fn update_cargo_coin_round_trip_e_corpo_zerado() {
        let payload = UpdateCargoCoin { coin: 987_654 };
        assert_eq!(UpdateCargoCoin::WIRE_LEN, 57);
        assert_eq!(round_trip(payload), payload);
        let mut cru = vec![0xFFu8; UpdateCargoCoin::WIRE_LEN];
        payload.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..16], &987_654i32.to_le_bytes());
        assert_eq!(&cru[16..57], &[0u8; 41], "resto do corpo zerado");
    }

    #[test]
    fn deposit_e_withdraw_round_trip_com_parm_i32() {
        let deposito = Deposit { coin: 1_500_000 };
        let saque = Withdraw { coin: -7 };
        assert_eq!(Deposit::WIRE_LEN, 16);
        assert_eq!(Withdraw::WIRE_LEN, 16);
        assert_eq!(round_trip(deposito), deposito);
        assert_eq!(round_trip(saque), saque);
        let mut cru = vec![0u8; Deposit::WIRE_LEN];
        deposito.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..16], &1_500_000i32.to_le_bytes());
    }
}
