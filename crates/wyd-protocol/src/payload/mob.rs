//! Entrada em cena: `STRUCT_MOB` (816 B) e `_MSG_CNFCharacterLogin` (0x0114).
//!
//! Offsets fechados contra `Basedef.h` (MSVC x86, alinhamento natural) e o porte Go
//! `w2pp-OpenWYD` (`mob.go`): `CNFCharacterLogin` tem 1832 B de fio (corpo 1820 B).

use crate::modelo::opcode::Opcode;
use crate::payload::selection::{StructItem, StructScore};
use crate::quadro::validacao::{check_len, PayloadError, WireField, WirePayload};

/// `STRUCT_MOB` (816 B): estado do personagem embarcado no `CNFCharacterLogin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructMob {
    /// Nome CP1252 (`MobName[16]`).
    pub mob_name: [u8; 16],
    /// Clã.
    pub clan: u8,
    /// Mercador.
    pub merchant: u8,
    /// Guilda.
    pub guild: u16,
    /// Classe.
    pub class: u8,
    /// Reservado.
    pub rsv: u16,
    /// Missão.
    pub quest: u8,
    /// Moeda.
    pub coin: i32,
    /// Experiência.
    pub exp: i64,
    /// Ponto salvo em X.
    pub spx: i16,
    /// Ponto salvo em Y.
    pub spy: i16,
    /// Score base.
    pub base_score: StructScore,
    /// Score corrente.
    pub current_score: StructScore,
    /// Equipamentos (`Equip[16]`).
    pub equip: [StructItem; 16],
    /// Mochila (`Carry[64]`).
    pub carry: [StructItem; 64],
    /// Máscara de skills aprendidas.
    pub learned_skill: i32,
    /// Magia.
    pub magic: u32,
    /// Pontos de score livres.
    pub score_bonus: u16,
    /// Pontos de especial livres.
    pub special_bonus: u16,
    /// Pontos de skill livres.
    pub skill_bonus: u16,
    /// Crítico.
    pub critical: u8,
    /// Save mana.
    pub save_mana: u8,
    /// Atalhos de skill (`SkillBar[4]`).
    pub skill_bar: [u8; 4],
    /// Nível da guilda.
    pub guild_level: u8,
    /// Regeneração de HP.
    pub regen_hp: u16,
    /// Regeneração de MP.
    pub regen_mp: u16,
    /// Resistências (`Resist[4]`).
    pub resist: [u8; 4],
    /// Padding até 816 B.
    pub padding: [u8; 6],
}

impl Default for StructMob {
    fn default() -> Self {
        Self {
            mob_name: [0; 16],
            clan: 0,
            merchant: 0,
            guild: 0,
            class: 0,
            rsv: 0,
            quest: 0,
            coin: 0,
            exp: 0,
            spx: 0,
            spy: 0,
            base_score: StructScore::default(),
            current_score: StructScore::default(),
            equip: [StructItem::VAZIO; 16],
            carry: [StructItem::VAZIO; 64],
            learned_skill: 0,
            magic: 0,
            score_bonus: 0,
            special_bonus: 0,
            skill_bonus: 0,
            critical: 0,
            save_mana: 0,
            skill_bar: [0; 4],
            guild_level: 0,
            regen_hp: 0,
            regen_mp: 0,
            resist: [0; 4],
            padding: [0; 6],
        }
    }
}

impl StructMob {
    /// Lê os 816 bytes do corpo.
    #[must_use]
    pub fn read_from(buf: &[u8]) -> Self {
        let mut mob = Self::default();
        mob.mob_name.copy_from_slice(&buf[0..16]);
        mob.clan = u8::read(buf, 16);
        mob.merchant = u8::read(buf, 17);
        mob.guild = u16::read(buf, 18);
        mob.class = u8::read(buf, 20);
        mob.rsv = u16::read(buf, 22);
        mob.quest = u8::read(buf, 24);
        mob.coin = i32::read(buf, 28);
        mob.exp = i64::read(buf, 32);
        mob.spx = i16::read(buf, 40);
        mob.spy = i16::read(buf, 42);
        mob.base_score = StructScore::read_from(&buf[44..92]);
        mob.current_score = StructScore::read_from(&buf[92..140]);
        for (index, item) in mob.equip.iter_mut().enumerate() {
            let off = 140 + index * 8;
            *item = StructItem::read_from(&buf[off..off + 8]);
        }
        for (index, item) in mob.carry.iter_mut().enumerate() {
            let off = 268 + index * 8;
            *item = StructItem::read_from(&buf[off..off + 8]);
        }
        mob.learned_skill = i32::read(buf, 780);
        mob.magic = u32::read(buf, 784);
        mob.score_bonus = u16::read(buf, 788);
        mob.special_bonus = u16::read(buf, 790);
        mob.skill_bonus = u16::read(buf, 792);
        mob.critical = u8::read(buf, 794);
        mob.save_mana = u8::read(buf, 795);
        mob.skill_bar.copy_from_slice(&buf[796..800]);
        mob.guild_level = u8::read(buf, 800);
        mob.regen_hp = u16::read(buf, 802);
        mob.regen_mp = u16::read(buf, 804);
        mob.resist.copy_from_slice(&buf[806..810]);
        mob.padding.copy_from_slice(&buf[810..816]);
        mob
    }

    /// Escreve os 816 bytes no corpo.
    pub fn write_into(&self, out: &mut [u8]) {
        out[0..16].copy_from_slice(&self.mob_name);
        self.clan.write(out, 16);
        self.merchant.write(out, 17);
        self.guild.write(out, 18);
        self.class.write(out, 20);
        self.rsv.write(out, 22);
        self.quest.write(out, 24);
        self.coin.write(out, 28);
        self.exp.write(out, 32);
        self.spx.write(out, 40);
        self.spy.write(out, 42);
        self.base_score.write_into(&mut out[44..92]);
        self.current_score.write_into(&mut out[92..140]);
        for (index, item) in self.equip.iter().enumerate() {
            let off = 140 + index * 8;
            item.write_into(&mut out[off..off + 8]);
        }
        for (index, item) in self.carry.iter().enumerate() {
            let off = 268 + index * 8;
            item.write_into(&mut out[off..off + 8]);
        }
        self.learned_skill.write(out, 780);
        self.magic.write(out, 784);
        self.score_bonus.write(out, 788);
        self.special_bonus.write(out, 790);
        self.skill_bonus.write(out, 792);
        self.critical.write(out, 794);
        self.save_mana.write(out, 795);
        out[796..800].copy_from_slice(&self.skill_bar);
        self.guild_level.write(out, 800);
        self.regen_hp.write(out, 802);
        self.regen_mp.write(out, 804);
        out[806..810].copy_from_slice(&self.resist);
        out[810..816].copy_from_slice(&self.padding);
    }
}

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
    fn struct_mob_offsets_match_basedef() {
        let mut mob = StructMob::default();
        mob.mob_name[..8].copy_from_slice(b"Ca\xe7adora");
        mob.class = 3;
        mob.coin = 500_000;
        mob.exp = 6_250_000;
        mob.spx = 1702;
        mob.spy = 1728;
        mob.current_score.level = 250;
        mob.equip[0].index = 1553;
        mob.carry[63].index = 402;
        mob.learned_skill = 65_535;
        mob.magic = 1000;
        mob.skill_bar[0] = 1;
        mob.regen_hp = 5;
        mob.resist[0] = 50;

        let mut raw = [0u8; 816];
        mob.write_into(&mut raw);
        assert_eq!(&raw[0..8], b"Ca\xe7adora");
        assert_eq!(raw[16..18], [0, 0]);
        assert_eq!(raw[20], 3);
        assert_eq!(i32::from_le_bytes(raw[28..32].try_into().unwrap()), 500_000);
        assert_eq!(
            i64::from_le_bytes(raw[32..40].try_into().unwrap()),
            6_250_000
        );
        assert_eq!(i16::from_le_bytes([raw[40], raw[41]]), 1702);
        assert_eq!(i32::from_le_bytes(raw[92..96].try_into().unwrap()), 250);
        assert_eq!(i16::from_le_bytes([raw[140], raw[141]]), 1553);
        assert_eq!(
            i16::from_le_bytes([raw[268 + 63 * 8], raw[268 + 63 * 8 + 1]]),
            402
        );
        assert_eq!(
            i32::from_le_bytes(raw[780..784].try_into().unwrap()),
            65_535
        );
        assert_eq!(u32::from_le_bytes(raw[784..788].try_into().unwrap()), 1000);
        assert_eq!(raw[796], 1);
        assert_eq!(u16::from_le_bytes([raw[802], raw[803]]), 5);
        assert_eq!(raw[806], 50);
        assert_eq!(StructMob::read_from(&raw), mob);
    }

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
