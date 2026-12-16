//! Seleção de personagem: `STRUCT_ITEM`, `STRUCT_SCORE`, `STRUCT_SELCHAR`,
//! `_MSG_CNFAccountLogin` (0x010A) e `_MSG_CharacterLoginFail` (0x0119).
//!
//! Layouts fechados contra `Basedef.h` (MSVC x86, alinhamento natural) e o porte Go
//! `w2pp-OpenWYD` (`selchar.go`): `CNFAccountLogin` tem 2008 B de fio (corpo 1996 B).
//! Os offsets abaixo são offsets do corpo do pacote (o `HEADER` ocupa 12 B).

use crate::modelo::opcode::Opcode;
use crate::quadro::validacao::{check_len, PayloadError, WireField, WirePayload};

/// `STRUCT_ITEM` (8 B): `sIndex` + 3 pares `(cEffect, cValue)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StructItem {
    /// Índice do item (`sIndex`).
    pub index: i16,
    /// Efeitos empacotados como `(effect, value)`.
    pub effect: [[u8; 2]; 3],
}

impl StructItem {
    /// Item vazio (`sIndex == 0` e efeitos zerados).
    pub const VAZIO: Self = Self {
        index: 0,
        effect: [[0, 0]; 3],
    };

    /// Lê 8 bytes do corpo.
    #[must_use]
    pub fn read_from(buf: &[u8]) -> Self {
        Self {
            index: i16::read(buf, 0),
            effect: [[buf[2], buf[3]], [buf[4], buf[5]], [buf[6], buf[7]]],
        }
    }

    /// Escreve os 8 bytes no corpo.
    pub fn write_into(&self, out: &mut [u8]) {
        self.index.write(out, 0);
        for (index, pair) in self.effect.iter().enumerate() {
            out[2 + index * 2] = pair[0];
            out[3 + index * 2] = pair[1];
        }
    }
}

/// `STRUCT_SCORE` (48 B): nível, atributos e pontos de HP/MP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StructScore {
    /// Nível.
    pub level: i32,
    /// Armadura.
    pub ac: i32,
    /// Dano.
    pub damage: i32,
    /// Byte de mercador.
    pub merchant: u8,
    /// Velocidade de corrida.
    pub attack_run: u8,
    /// Direção.
    pub direction: u8,
    /// Taxa de caos.
    pub chaos_rate: u8,
    /// HP máximo.
    pub max_hp: i32,
    /// MP máximo.
    pub max_mp: i32,
    /// HP atual.
    pub hp: i32,
    /// MP atual.
    pub mp: i32,
    /// Força.
    pub strength: i16,
    /// Inteligência.
    pub intelligence: i16,
    /// Destreza.
    pub dexterity: i16,
    /// Constituição.
    pub constitution: i16,
    /// Especiais (`Special[4]`).
    pub special: [i16; 4],
}

impl StructScore {
    /// Lê 48 bytes do corpo.
    #[must_use]
    pub fn read_from(buf: &[u8]) -> Self {
        let mut special = [0i16; 4];
        for (index, slot) in special.iter_mut().enumerate() {
            *slot = i16::read(buf, 40 + index * 2);
        }
        Self {
            level: i32::read(buf, 0),
            ac: i32::read(buf, 4),
            damage: i32::read(buf, 8),
            merchant: u8::read(buf, 12),
            attack_run: u8::read(buf, 13),
            direction: u8::read(buf, 14),
            chaos_rate: u8::read(buf, 15),
            max_hp: i32::read(buf, 16),
            max_mp: i32::read(buf, 20),
            hp: i32::read(buf, 24),
            mp: i32::read(buf, 28),
            strength: i16::read(buf, 32),
            intelligence: i16::read(buf, 34),
            dexterity: i16::read(buf, 36),
            constitution: i16::read(buf, 38),
            special,
        }
    }

    /// Escreve os 48 bytes no corpo.
    pub fn write_into(&self, out: &mut [u8]) {
        self.level.write(out, 0);
        self.ac.write(out, 4);
        self.damage.write(out, 8);
        self.merchant.write(out, 12);
        self.attack_run.write(out, 13);
        self.direction.write(out, 14);
        self.chaos_rate.write(out, 15);
        self.max_hp.write(out, 16);
        self.max_mp.write(out, 20);
        self.hp.write(out, 24);
        self.mp.write(out, 28);
        self.strength.write(out, 32);
        self.intelligence.write(out, 34);
        self.dexterity.write(out, 36);
        self.constitution.write(out, 38);
        for (index, value) in self.special.iter().enumerate() {
            value.write(out, 40 + index * 2);
        }
    }
}

/// `STRUCT_SELCHAR` (840 B): quatro vagas da tela de seleção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelChar {
    /// Pontos de retorno em X por vaga.
    pub spx: [i16; 4],
    /// Pontos de retorno em Y por vaga.
    pub spy: [i16; 4],
    /// Nomes CP1252 por vaga.
    pub name: [[u8; 16]; 4],
    /// Score por vaga.
    pub score: [StructScore; 4],
    /// Equipamentos visuais por vaga (16 itens).
    pub equip: [[StructItem; 16]; 4],
    /// Guilda por vaga.
    pub guild: [u16; 4],
    /// Moeda por vaga.
    pub coin: [i32; 4],
    /// Experiência por vaga.
    pub exp: [i64; 4],
}

impl Default for SelChar {
    fn default() -> Self {
        Self {
            spx: [0; 4],
            spy: [0; 4],
            name: [[0u8; 16]; 4],
            score: [StructScore::default(); 4],
            equip: [[StructItem::VAZIO; 16]; 4],
            guild: [0; 4],
            coin: [0; 4],
            exp: [0; 4],
        }
    }
}

impl SelChar {
    /// Lê os 840 bytes do corpo.
    #[must_use]
    pub fn read_from(buf: &[u8]) -> Self {
        let mut sel = Self::default();
        for slot in 0..4 {
            sel.spx[slot] = i16::read(buf, slot * 2);
            sel.spy[slot] = i16::read(buf, 8 + slot * 2);
            sel.name[slot].copy_from_slice(&buf[16 + slot * 16..32 + slot * 16]);
            sel.score[slot] = StructScore::read_from(&buf[80 + slot * 48..128 + slot * 48]);
            for (index, item) in sel.equip[slot].iter_mut().enumerate() {
                let off = 272 + slot * 128 + index * 8;
                *item = StructItem::read_from(&buf[off..off + 8]);
            }
            sel.guild[slot] = u16::read(buf, 784 + slot * 2);
            sel.coin[slot] = i32::read(buf, 792 + slot * 4);
            sel.exp[slot] = i64::read(buf, 808 + slot * 8);
        }
        sel
    }

    /// Escreve os 840 bytes no corpo.
    pub fn write_into(&self, out: &mut [u8]) {
        for slot in 0..4 {
            self.spx[slot].write(out, slot * 2);
            self.spy[slot].write(out, 8 + slot * 2);
            out[16 + slot * 16..32 + slot * 16].copy_from_slice(&self.name[slot]);
            self.score[slot].write_into(&mut out[80 + slot * 48..128 + slot * 48]);
            for (index, item) in self.equip[slot].iter().enumerate() {
                let off = 272 + slot * 128 + index * 8;
                item.write_into(&mut out[off..off + 8]);
            }
            self.guild[slot].write(out, 784 + slot * 2);
            self.coin[slot].write(out, 792 + slot * 4);
            self.exp[slot].write(out, 808 + slot * 8);
        }
    }
}

/// `_MSG_CNFAccountLogin` (`0x010A`): 2008 B de fio, corpo de 1996 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CNFAccountLogin {
    /// `HashKeyTable[16]`.
    pub hash_key_table: [u8; 16],
    /// `Unknow_28` (o valor 1 evita recriar as poções iniciais).
    pub unknow_28: u32,
    /// Lista de personagens das quatro vagas.
    pub sel: SelChar,
    /// Baú da conta (`Cargo[128]`).
    pub cargo: [StructItem; 128],
    /// Moeda da conta.
    pub coin: i32,
    /// Nome da conta (`AccountName[16]`).
    pub account_name: [u8; 16],
    /// Chaves (`Keys[12]`).
    pub keys: [u8; 12],
    /// Cauda zerada de 80 B.
    pub tail: [u8; 80],
}

impl Default for CNFAccountLogin {
    fn default() -> Self {
        Self {
            hash_key_table: [0; 16],
            unknow_28: 0,
            sel: SelChar::default(),
            cargo: [StructItem::VAZIO; 128],
            coin: 0,
            account_name: [0; 16],
            keys: [0; 12],
            tail: [0; 80],
        }
    }
}

impl WirePayload for CNFAccountLogin {
    const OPCODE: Opcode = Opcode::CNFAccountLogin;
    const WIRE_LEN: usize = 2008;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        let body = &packet[12..];
        let mut cargo = [StructItem::VAZIO; 128];
        for (index, item) in cargo.iter_mut().enumerate() {
            let off = 860 + index * 8;
            *item = StructItem::read_from(&body[off..off + 8]);
        }
        let mut account_name = [0u8; 16];
        account_name.copy_from_slice(&body[1888..1904]);
        let mut keys = [0u8; 12];
        keys.copy_from_slice(&body[1904..1916]);
        let mut tail = [0u8; 80];
        tail.copy_from_slice(&body[1916..1996]);
        Ok(Self {
            hash_key_table: body[0..16].try_into().expect("16 bytes"),
            unknow_28: u32::read(body, 16),
            sel: SelChar::read_from(&body[20..860]),
            cargo,
            coin: i32::read(body, 1884),
            account_name,
            keys,
            tail,
        })
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        let body = &mut packet[12..];
        body[0..16].copy_from_slice(&self.hash_key_table);
        self.unknow_28.write(body, 16);
        self.sel.write_into(&mut body[20..860]);
        for (index, item) in self.cargo.iter().enumerate() {
            let off = 860 + index * 8;
            item.write_into(&mut body[off..off + 8]);
        }
        self.coin.write(body, 1884);
        body[1888..1904].copy_from_slice(&self.account_name);
        body[1904..1916].copy_from_slice(&self.keys);
        body[1916..1996].copy_from_slice(&self.tail);
        Ok(())
    }
}

/// `_MSG_CharacterLoginFail` (`0x0119`): header-only de 12 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CharacterLoginFail;

impl WirePayload for CharacterLoginFail {
    const OPCODE: Opcode = Opcode::CharacterLoginFail;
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

    fn item(index: i16) -> StructItem {
        StructItem {
            index,
            effect: [[43, 5], [1, 2], [0, 0]],
        }
    }

    #[test]
    fn struct_item_and_score_roundtrip_offsets() {
        let item = item(861);
        let mut raw = [0u8; 8];
        item.write_into(&mut raw);
        assert_eq!(StructItem::read_from(&raw), item);
        assert_eq!(i16::from_le_bytes([raw[0], raw[1]]), 861);
        assert_eq!(raw[2..5], [43, 5, 1]);

        let score = StructScore {
            level: 50,
            ac: 100,
            damage: 150,
            merchant: 8,
            attack_run: 10,
            direction: 2,
            chaos_rate: 0,
            max_hp: 6100,
            max_mp: 2050,
            hp: 6100,
            mp: 2050,
            strength: 35,
            intelligence: 20,
            dexterity: 20,
            constitution: 26,
            special: [1, 2, 3, 4],
        };
        let mut bytes = [0u8; 48];
        score.write_into(&mut bytes);
        assert_eq!(StructScore::read_from(&bytes), score);
        assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), 50);
        assert_eq!(i16::from_le_bytes([bytes[40], bytes[41]]), 1);
    }

    #[test]
    fn selchar_and_cnf_account_login_roundtrip() {
        let mut sel = SelChar::default();
        sel.spx[3] = 1702;
        sel.spy[3] = 1728;
        sel.name[3][..8].copy_from_slice(b"Ca\xe7adora");
        sel.score[3] = StructScore {
            level: 250,
            max_hp: 31_100,
            max_mp: 10_050,
            hp: 31_100,
            mp: 10_050,
            strength: 72,
            intelligence: 60,
            dexterity: 135,
            constitution: 93,
            ..StructScore::default()
        };
        sel.equip[3][0] = item(1553);
        sel.guild[3] = 7;
        sel.coin[3] = 500_000;
        sel.exp[3] = 6_250_000;
        let mut account_name = [0u8; 16];
        account_name[..7].copy_from_slice(b"teste01");
        let mut cargo = [StructItem::VAZIO; 128];
        cargo[0] = item(402);
        let cnf = CNFAccountLogin {
            unknow_28: 1,
            sel,
            cargo,
            coin: 123,
            account_name,
            ..CNFAccountLogin::default()
        };

        let mut packet = vec![0u8; CNFAccountLogin::WIRE_LEN];
        cnf.encode_into(&mut packet).expect("encode");
        assert_eq!(
            &packet[12 + 20 + 16 + 3 * 16..12 + 20 + 16 + 3 * 16 + 8],
            b"Ca\xe7adora"
        );
        assert_eq!(
            u32::from_le_bytes(packet[12 + 16..12 + 20].try_into().unwrap()),
            1
        );
        let coin_off = 12 + 20 + 792 + 3 * 4;
        assert_eq!(
            i32::from_le_bytes(packet[coin_off..coin_off + 4].try_into().unwrap()),
            500_000
        );
        assert_eq!(CNFAccountLogin::decode(&packet).expect("decode"), cnf);
    }

    #[test]
    fn cnf_account_login_uses_exact_wire_length() {
        let cnf = CNFAccountLogin::default();
        assert_eq!(CNFAccountLogin::WIRE_LEN, 2008);
        assert_eq!(CNFAccountLogin::OPCODE.wire(), 0x010a);
        assert_eq!(round_trip(cnf), cnf);
        assert_eq!(CharacterLoginFail::WIRE_LEN, 12);
        assert_eq!(CharacterLoginFail::OPCODE.wire(), 0x0119);
        assert_eq!(round_trip(CharacterLoginFail), CharacterLoginFail);
    }
}
