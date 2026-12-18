//! Entrada em cena: `_MSG_CNFCharacterLogin` (0x0114).
//!
//! Offsets fechados contra `Basedef.h` (MSVC x86, alinhamento natural) e o porte Go
//! `w2pp-OpenWYD` (`mob.go`): `CNFCharacterLogin` tem 1832 B de fio (corpo 1820 B).

use crate::modelo::opcode::Opcode;
use crate::payload::estado_personagem::StructMob;
use crate::quadro::validacao::{check_len, PayloadError, WireField, WirePayload};

/// `_MSG_CNFCharacterLogin` (`0x0114`): 1832 B de fio, corpo de 1820 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CNFCharacterLogin {
    /// Posição de entrada em X.
    pub pos_x: i16,
    /// Posição de entrada em Y.
    pub pos_y: i16,
    /// Personagem embarcado.
    pub mob: StructMob,
    /// Reservado (`unk[208]`).
    pub unknown: [u8; 208],
    /// Vaga selecionada.
    pub slot: u16,
    /// Id do cliente na cena.
    pub client_id: u16,
    /// Clima.
    pub weather: u16,
    /// Atalhos de skill (`ShortSkill[16]`).
    pub short_skill: [u8; 16],
    /// Reservado (`Unk[2]`).
    pub unk: [u8; 2],
    /// Reservado (`Unk2[765]`).
    pub unk2: [u8; 765],
    /// Cauda até 1820 B.
    pub tail: [u8; 3],
}

impl Default for CNFCharacterLogin {
    fn default() -> Self {
        Self {
            pos_x: 0,
            pos_y: 0,
            mob: StructMob::default(),
            unknown: [0; 208],
            slot: 0,
            client_id: 0,
            weather: 0,
            short_skill: [0; 16],
            unk: [0; 2],
            unk2: [0; 765],
            tail: [0; 3],
        }
    }
}

impl WirePayload for CNFCharacterLogin {
    const OPCODE: Opcode = Opcode::CNFCharacterLogin;
    const WIRE_LEN: usize = 1832;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        let body = &packet[12..];
        let mut unknown = [0u8; 208];
        unknown.copy_from_slice(&body[820..1028]);
        let mut short_skill = [0u8; 16];
        short_skill.copy_from_slice(&body[1034..1050]);
        let mut unk = [0u8; 2];
        unk.copy_from_slice(&body[1050..1052]);
        let mut unk2 = [0u8; 765];
        unk2.copy_from_slice(&body[1052..1817]);
        let mut tail = [0u8; 3];
        tail.copy_from_slice(&body[1817..1820]);
        Ok(Self {
            pos_x: i16::read(body, 0),
            pos_y: i16::read(body, 2),
            mob: StructMob::read_from(&body[4..820]),
            unknown,
            slot: u16::read(body, 1028),
            client_id: u16::read(body, 1030),
            weather: u16::read(body, 1032),
            short_skill,
            unk,
            unk2,
            tail,
        })
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        let body = &mut packet[12..];
        self.pos_x.write(body, 0);
        self.pos_y.write(body, 2);
        self.mob.write_into(&mut body[4..820]);
        body[820..1028].copy_from_slice(&self.unknown);
        self.slot.write(body, 1028);
        self.client_id.write(body, 1030);
        self.weather.write(body, 1032);
        body[1034..1050].copy_from_slice(&self.short_skill);
        body[1050..1052].copy_from_slice(&self.unk);
        body[1052..1817].copy_from_slice(&self.unk2);
        body[1817..1820].copy_from_slice(&self.tail);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnf_character_login_roundtrip_and_length() {
        let mut mob_name = [0u8; 16];
        mob_name[..8].copy_from_slice(b"Ca\xe7adora");
        let mut short_skill = [0u8; 16];
        short_skill[0] = 7;
        let cnf = CNFCharacterLogin {
            pos_x: 1702,
            pos_y: 1728,
            mob: StructMob {
                mob_name,
                ..StructMob::default()
            },
            slot: 3,
            client_id: 11,
            weather: 1,
            short_skill,
            ..CNFCharacterLogin::default()
        };
        let mut packet = vec![0u8; CNFCharacterLogin::WIRE_LEN];
        cnf.encode_into(&mut packet).expect("encode");
        assert_eq!(&packet[12 + 4..12 + 12], b"Ca\xe7adora");
        assert_eq!(
            u16::from_le_bytes(packet[12 + 1028..12 + 1030].try_into().unwrap()),
            3
        );
        assert_eq!(
            u16::from_le_bytes(packet[12 + 1030..12 + 1032].try_into().unwrap()),
            11
        );
        assert_eq!(CNFCharacterLogin::decode(&packet).expect("decode"), cnf);
        assert_eq!(CNFCharacterLogin::WIRE_LEN, 1832);
        assert_eq!(CNFCharacterLogin::OPCODE.wire(), 0x0114);
    }
}
