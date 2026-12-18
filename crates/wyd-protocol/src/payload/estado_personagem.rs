//! Estado do personagem em cena: `STRUCT_MOB` (816 B).
//!
//! Offsets fechados contra `Basedef.h` (MSVC x86, alinhamento natural) e o porte Go
//! `w2pp-OpenWYD` (`mob.go`). `STRUCT_MOB` é embarcado em `_MSG_CNFCharacterLogin`
//! (ver [`super::entrada_em_cena`]).

use crate::payload::personagem::{StructItem, StructScore};
use crate::quadro::validacao::WireField;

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
}
