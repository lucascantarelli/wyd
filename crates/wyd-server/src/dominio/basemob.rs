//! Decodificação pura dos templates reais `BaseMob` das quatro classes.
//!
//! Os arquivos de 816 B (`STRUCT_MOB` do `Basedef.h`) foram recuperados do
//! histórico (`4a53d027`) e conferem com os SHA-256 de `classes.md` §1.2. O
//! domínio expõe os valores que a criação persiste e as linhas de inventário
//! derivadas do template, sem SQL, socket, ambiente ou relógio.

use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::personagem::ScoreResumo;

/// `sizeof(STRUCT_MOB)`.
pub const TAMANHO_BASE_MOB: usize = 816;
/// `EF_AMOUNT` (`ItemEffect.h`): quantidade da pilha em `stEffect[0]`.
pub const EF_AMOUNT: u8 = 61;
/// `EF_SANC` (`ItemEffect.h`): refino do item em `stEffect`.
pub use wyd_core::modelo::nivel_item::EF_SANC;
/// `EF_GRADE0` (`ItemEffect.h`): grau do chefe no `Equip[0]`.
pub const EF_GRADE0: u8 = 100;
/// Item do kill mark (`ProcessDBMessage.cpp`).
pub const KILL_MARK_ITEM: i16 = 547;
/// Slot persistido do kill mark (`16 + Carry[63]`).
pub const SLOT_KILL_MARK: i16 = 79;
/// CP 0 neutro (`0x4B` = 75): PKPoint em `MobName[12]` e `ChaosRate`; vem do efeito do kill mark.
pub const PK_NEUTRAL: u8 = 75;
/// `EF_CURKILL`/`EF_LTOTKILL`/`EF_HTOTKILL` fixos no item 547.
pub const KILL_MARK_EFFECTS: [[u8; 2]; 3] = [[PK_NEUTRAL, 0], [76, 0], [77, 0]];

const BASE_MOB_TK: &[u8] = include_bytes!("../../assets/basemob/TK");
const BASE_MOB_FM: &[u8] = include_bytes!("../../assets/basemob/FM");
const BASE_MOB_BM: &[u8] = include_bytes!("../../assets/basemob/BM");
const BASE_MOB_HT: &[u8] = include_bytes!("../../assets/basemob/HT");

/// `STRUCT_ITEM` (8 B) do template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ItemBaseMob {
    /// `sIndex`.
    pub index: i16,
    /// Três pares `(efeito, valor)`.
    pub effects: [[u8; 2]; 3],
}

impl ItemBaseMob {
    /// Slot vazio do template.
    pub const VAZIO: Self = Self {
        index: 0,
        effects: [[0; 2]; 3],
    };

    /// `true` quando `sIndex == 0`.
    #[must_use]
    pub const fn vazio(self) -> bool {
        self.index == 0
    }

    /// Quantidade persistida: `EF_AMOUNT` em `stEffect[0]` ou 1.
    #[must_use]
    pub fn quantidade(self) -> i32 {
        if self.vazio() {
            return 0;
        }
        if self.effects[0][0] == EF_AMOUNT && self.effects[0][1] > 0 {
            i32::from(self.effects[0][1])
        } else {
            1
        }
    }
}

/// Linha inicial de `game.character_item`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemInicial {
    /// Slot persistido (0–15 equipamento, 16–79 mochila).
    pub slot: i16,
    /// `item_index`.
    pub item_index: i16,
    /// Quantidade (`qty`).
    pub qty: i32,
}

/// Template `BaseMob` decodificado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseMob {
    /// Ouro (`Coin@28`).
    pub coin: i64,
    /// `SPX@40` (ponto de save/posição inicial X).
    pub spx: i16,
    /// `SPY@42` (ponto de save/posição inicial Y).
    pub spy: i16,
    /// Score base; `chaos_rate` normalizado para CP neutro.
    pub base_score: ScoreResumo,
    /// Score corrente; `chaos_rate` normalizado para CP neutro.
    pub current_score: ScoreResumo,
    /// `Equip[16]`.
    pub equip: [ItemBaseMob; 16],
    /// `Carry[64]`.
    pub carry: [ItemBaseMob; 64],
    /// Mágica/maestria (`LearnedSkill@780`).
    pub learned_skill: i64,
    /// `Magic@784`.
    pub magic: i32,
    /// `ScoreBonus@788`.
    pub score_bonus: i32,
    /// `SpecialBonus@790`.
    pub special_bonus: i32,
    /// `SkillBonus@792`.
    pub skill_bonus: i32,
    /// `Critical@794`.
    pub critical: i16,
    /// `SaveMana@795`.
    pub save_mana: i16,
    /// `SkillBar[4]@796`.
    pub skill_bar: [u8; 4],
    /// `RegenHP@802`.
    pub regen_hp: i16,
    /// `RegenMP@804`.
    pub regen_mp: i16,
    /// `Resist[4]@806`.
    pub resist: [i16; 4],
}

fn ler_i16(buf: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([buf[off], buf[off + 1]])
}

fn ler_i32(buf: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn ler_item(buf: &[u8], off: usize) -> ItemBaseMob {
    ItemBaseMob {
        index: ler_i16(buf, off),
        effects: [
            [buf[off + 2], buf[off + 3]],
            [buf[off + 4], buf[off + 5]],
            [buf[off + 6], buf[off + 7]],
        ],
    }
}

fn ler_score(buf: &[u8], off: usize) -> ScoreResumo {
    let mut special = [0i16; 4];
    for (indice, valor) in special.iter_mut().enumerate() {
        *valor = ler_i16(buf, off + 40 + indice * 2);
    }
    ScoreResumo {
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
        special,
    }
}

fn bytes_da_classe(classe: Classe) -> &'static [u8] {
    match classe {
        Classe::TransKnight => BASE_MOB_TK,
        Classe::Foema => BASE_MOB_FM,
        Classe::BeastMaster => BASE_MOB_BM,
        Classe::Huntress => BASE_MOB_HT,
    }
}

impl BaseMob {
    /// Decodifica um `STRUCT_MOB` de 816 bytes; `None` para tamanho errado.
    #[must_use]
    pub fn decodificar(buf: &[u8]) -> Option<Self> {
        if buf.len() != TAMANHO_BASE_MOB {
            return None;
        }
        let mut equip = [ItemBaseMob::VAZIO; 16];
        for (indice, item) in equip.iter_mut().enumerate() {
            *item = ler_item(buf, 140 + indice * 8);
        }
        let mut carry = [ItemBaseMob::VAZIO; 64];
        for (indice, item) in carry.iter_mut().enumerate() {
            *item = ler_item(buf, 268 + indice * 8);
        }
        let mut base_score = ler_score(buf, 44);
        let mut current_score = ler_score(buf, 92);
        base_score.chaos_rate = PK_NEUTRAL;
        current_score.chaos_rate = PK_NEUTRAL;
        Some(Self {
            coin: i64::from(ler_i32(buf, 28)),
            spx: ler_i16(buf, 40),
            spy: ler_i16(buf, 42),
            base_score,
            current_score,
            equip,
            carry,
            learned_skill: i64::from(ler_i32(buf, 780)),
            magic: ler_i32(buf, 784),
            score_bonus: i32::from(i16::from_le_bytes([buf[788], buf[789]])),
            special_bonus: i32::from(ler_i16(buf, 790)),
            skill_bonus: i32::from(ler_i16(buf, 792)),
            critical: i16::from(buf[794]),
            save_mana: i16::from(buf[795]),
            skill_bar: [buf[796], buf[797], buf[798], buf[799]],
            regen_hp: ler_i16(buf, 802),
            regen_mp: ler_i16(buf, 804),
            resist: [
                i16::from(buf[806] as i8),
                i16::from(buf[807] as i8),
                i16::from(buf[808] as i8),
                i16::from(buf[809] as i8),
            ],
        })
    }

    /// Template real embutido da classe.
    #[must_use]
    pub fn da_classe(classe: Classe) -> Self {
        Self::decodificar(bytes_da_classe(classe)).expect("BaseMob embutido deve ter 816 bytes")
    }

    /// Linhas iniciais do inventário: equipamento, mochila e kill mark.
    #[must_use]
    pub fn itens_iniciais(&self) -> Vec<ItemInicial> {
        let mut itens = Vec::with_capacity(12);
        for (slot, item) in self.equip.iter().enumerate() {
            if !item.vazio() {
                itens.push(ItemInicial {
                    slot: i16::try_from(slot).unwrap_or(0),
                    item_index: item.index,
                    qty: item.quantidade(),
                });
            }
        }
        for (slot, item) in self.carry.iter().take(63).enumerate() {
            if !item.vazio() {
                itens.push(ItemInicial {
                    slot: i16::try_from(16 + slot).unwrap_or(0),
                    item_index: item.index,
                    qty: item.quantidade(),
                });
            }
        }
        itens.push(ItemInicial {
            slot: SLOT_KILL_MARK,
            item_index: KILL_MARK_ITEM,
            qty: 1,
        });
        itens
    }

    /// Rosto padrão da classe (`Equip[0]` do template).
    #[must_use]
    pub fn rosto_da_classe(classe: Classe) -> ItemBaseMob {
        Self::da_classe(classe).equip[0]
    }

    /// Rosto evoluído para Arch/Celestial (`MortalFace + 5 + Class`, `classes.md` §4):
    /// TK 6, Foema 16, BeastMaster 26 e Huntress 36.
    #[must_use]
    pub fn rosto_da_classe_evoluida(classe: Classe) -> ItemBaseMob {
        let mut rosto = Self::rosto_da_classe(classe);
        rosto.index = rosto.index.saturating_add(5);
        rosto
    }
}

/// Converte o código 0–3 do cliente para a classe jogável.
#[must_use]
pub fn classe_do_codigo(codigo: i16) -> Option<Classe> {
    usize::try_from(codigo)
        .ok()
        .and_then(|indice| Classe::TODAS.get(indice).copied())
}

/// `Merchant` do template: 0 em TK/HT e 16 em FM/BM.
#[must_use]
pub const fn merchant_da_classe(classe: Classe) -> u8 {
    match classe {
        Classe::TransKnight | Classe::Huntress => 0,
        Classe::Foema | Classe::BeastMaster => 16,
    }
}

#[cfg(test)]
mod testes;
