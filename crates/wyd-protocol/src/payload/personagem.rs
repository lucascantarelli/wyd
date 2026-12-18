//! Personagem: criação, remoção, login e estruturas comuns de item/score.
//!
//! `STRUCT_ITEM` e `STRUCT_SCORE` são compartilhados pela seleção de personagem
//! e pela entrada em cena; os offsets vêm de `Basedef.h` (MSVC x86, alinhamento
//! natural) e do porte Go `w2pp-OpenWYD`.

use crate::quadro::validacao::{wire_payload, PayloadError, WireField, WirePayload};

wire_payload!(
    CreateCharacter,
    CreateCharacter,
    36,
    [
        (12, slot, i32),
        (16, mob_name, [u8; 16]),
        (32, mob_class, i32),
    ]
);

wire_payload!(
    DeleteCharacter,
    DeleteCharacter,
    44,
    [
        (12, slot, i32),
        (16, mob_name, [u8; 16]),
        (32, password, [u8; 12]),
    ]
);

wire_payload!(
    CharacterLogin,
    CharacterLogin,
    20,
    [(12, slot, i32), (16, force, i32)]
);

impl CharacterLogin {
    /// Tamanho que o cliente 7662 envia no `_MSG_CharacterLogin` real.
    ///
    /// Prova viva (2026-11-11): o log do canal recusava a seleção do cliente com
    /// `esperado 20, recebido 36`. O corpo do 7662 tem 24 B (16 B após `force`), dos quais
    /// só `slot`/`force` foram observados; o resto fica UNVERIFIED e não vira campo.
    pub const WIRE_LEN_CLIENTE: usize = 36;

    /// Decodifica o `_MSG_CharacterLogin` do cliente, aceitando os dois tamanhos provados.
    ///
    /// O corpo extra do 7662 é descartado: `slot`/`force` estão nos mesmos offsets, então a
    /// leitura continua estrita sobre o que importa (nenhum campo é inventado).
    pub fn decode_client(frame: &[u8]) -> Result<Self, PayloadError> {
        match frame.len() {
            Self::WIRE_LEN_CLIENTE => Self::decode(&frame[..Self::WIRE_LEN]),
            _ => Self::decode(frame),
        }
    }
}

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
    fn create_and_delete_character_round_trip() {
        let mut mob_name = [0u8; 16];
        mob_name[..3].copy_from_slice(b"Kae");
        let create = CreateCharacter {
            slot: 2,
            mob_name,
            mob_class: 3,
        };
        assert_eq!(round_trip(create), create);

        let delete = DeleteCharacter {
            slot: 1,
            mob_name,
            password: [9u8; 12],
        };
        assert_eq!(round_trip(delete), delete);
    }

    #[test]
    fn character_login_round_trip() {
        let login = CharacterLogin { slot: 3, force: 1 };
        assert_eq!(CharacterLogin::WIRE_LEN, 20);
        assert_eq!(round_trip(login), login);
    }

    #[test]
    fn character_login_do_cliente_7662_tem_36_bytes() {
        // O cliente real manda 24 B de corpo; os 16 B extras não são campos portados.
        let mut curto = vec![0u8; CharacterLogin::WIRE_LEN];
        CharacterLogin { slot: 2, force: 0 }
            .encode_into(&mut curto)
            .expect("corpo");
        let mut frame = vec![0u8; CharacterLogin::WIRE_LEN_CLIENTE];
        frame[..CharacterLogin::WIRE_LEN].copy_from_slice(&curto); // 16 B de cauda UNVERIFIED
        let lido = CharacterLogin::decode_client(&frame).expect("36 bytes aceitos");
        assert_eq!(lido.slot, 2);
        assert_eq!(lido.force, 0);
        assert_eq!(
            CharacterLogin::decode_client(&frame[..CharacterLogin::WIRE_LEN]).map(|p| p.slot),
            Ok(2),
            "o tamanho curto dos testes continua valendo"
        );
        assert!(CharacterLogin::decode_client(&frame[..25]).is_err());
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
}
