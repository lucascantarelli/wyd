//! Decodificação do `STRUCT_MOB` (816 B) de template de NPC.

use super::{ErroNpc, ScoreNpc};

/// `sizeof(STRUCT_MOB)` do template de NPC.
pub(super) const TAMANHO_TEMPLATE_NPC: usize = 816;
const OFF_CLAN: usize = 16;
const OFF_MOB_MERCHANT: usize = 17;
const OFF_COIN: usize = 28;
const OFF_EXP: usize = 32;
const OFF_SCORE: usize = 92;
const OFF_EQUIP: usize = 140;
const OFF_CARRY: usize = 268;

/// `STRUCT_ITEM` (8 B) do template de NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ItemNpc {
    /// `sIndex`.
    pub index: i16,
    /// Três pares `(efeito, valor)`.
    pub effects: [[u8; 2]; 3],
}

/// Template `STRUCT_MOB` de NPC decodificado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateNpc {
    /// `Clan@16`.
    pub clan: u8,
    /// `MobMerchant@17`.
    pub mob_merchant: u8,
    /// `Coin@28` (recompensa em ouro).
    pub coin: i32,
    /// `Exp@32` (recompensa de EXP).
    pub exp: i64,
    /// `CurrentScore@92`.
    pub score: ScoreNpc,
    /// `Equip[16]` com o `sIndex` cru de cada slot.
    pub equip: [u16; 16],
    /// Valor de `EF_GRADE0` (`100`) em `Equip[0]` (0 quando ausente).
    pub grade: u8,
    /// `Carry[64]` (mochila do template; a loja usa `content.npc_shop_item`).
    pub carry: [ItemNpc; 64],
}

fn ler_i16(buf: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([buf[off], buf[off + 1]])
}

fn ler_i32(buf: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn ler_i64(buf: &[u8], off: usize) -> i64 {
    i64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

fn ler_item(buf: &[u8], off: usize) -> ItemNpc {
    ItemNpc {
        index: ler_i16(buf, off),
        effects: [
            [buf[off + 2], buf[off + 3]],
            [buf[off + 4], buf[off + 5]],
            [buf[off + 6], buf[off + 7]],
        ],
    }
}

fn ler_score(buf: &[u8], off: usize) -> ScoreNpc {
    ScoreNpc {
        level: ler_i32(buf, off),
        ac: ler_i32(buf, off + 4),
        damage: ler_i32(buf, off + 8),
        merchant: buf[off + 12],
        attack_run: buf[off + 13],
        direction: buf[off + 14],
        chaos_rate: buf[off + 15],
        max_hp: ler_i32(buf, off + 16),
        max_mp: ler_i32(buf, off + 20),
        hp: ler_i32(buf, off + 24),
        mp: ler_i32(buf, off + 28),
        strength: ler_i16(buf, off + 32),
        intelligence: ler_i16(buf, off + 34),
        dexterity: ler_i16(buf, off + 36),
        constitution: ler_i16(buf, off + 38),
    }
}

impl TemplateNpc {
    /// Decodifica um `STRUCT_MOB` de 816 B; tamanho diferente é [`ErroNpc::TemplateInvalido`].
    pub(super) fn decodificar(nome: &str, buf: &[u8]) -> Result<Self, ErroNpc> {
        if buf.len() != TAMANHO_TEMPLATE_NPC {
            return Err(ErroNpc::TemplateInvalido(format!(
                "{nome}: {} bytes (esperado {TAMANHO_TEMPLATE_NPC})",
                buf.len()
            )));
        }
        let mut equip = [0u16; 16];
        for (indice, slot) in equip.iter_mut().enumerate() {
            let off = OFF_EQUIP + indice * 8;
            *slot = u16::from_le_bytes([buf[off], buf[off + 1]]);
        }
        let equip_0 = ler_item(buf, OFF_EQUIP);
        let grade = equip_0
            .effects
            .iter()
            .find(|par| par[0] == super::super::basemob::EF_GRADE0)
            .map_or(0, |par| par[1]);
        let mut carry = [ItemNpc::default(); 64];
        for (indice, slot) in carry.iter_mut().enumerate() {
            *slot = ler_item(buf, OFF_CARRY + indice * 8);
        }
        Ok(Self {
            clan: buf[OFF_CLAN],
            mob_merchant: buf[OFF_MOB_MERCHANT],
            coin: ler_i32(buf, OFF_COIN),
            exp: ler_i64(buf, OFF_EXP),
            score: ler_score(buf, OFF_SCORE),
            equip,
            grade,
            carry,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn decodifica_coin_e_exp_nos_offsets_do_struct_mob() {
        let mut buf = [0u8; TAMANHO_TEMPLATE_NPC];
        buf[OFF_COIN..OFF_COIN + 4].copy_from_slice(&50i32.to_le_bytes());
        buf[OFF_EXP..OFF_EXP + 8].copy_from_slice(&322i64.to_le_bytes());
        let template = TemplateNpc::decodificar("Gremlin", &buf).expect("template válido");
        assert_eq!(template.coin, 50);
        assert_eq!(template.exp, 322);
        assert_eq!(template.carry[0].index, 0);
    }
}
