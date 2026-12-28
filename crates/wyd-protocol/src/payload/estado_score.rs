//! `_MSG_UpdateScore` (`0x0336`, S→C): `STRUCT_SCORE` e status do personagem em cena.
//!
//! Layout de 152 B (corpo de 140 B) extraído da referência OpenWYD
//! (`internal/protocol/score.go`, `MSG_UpdateScore`): `STRUCT_SCORE` no início do corpo
//! (offsets de [`super::personagem::StructScore`] + 12 B de cabeçalho), seguido de
//! `Critical@60`, `SaveMana@61`, `Affect[32]@62` (u16), `Guild@126`, `GuildLevel@128`,
//! `Resist[4]@130` (bytes crus), 2 B zerados, `CurrHp@136`, `CurrMp@140`, `Magic@144` e
//! `Special[4]@148` = `0xCC` (quirk legado). `HEADER.ID` é a conexão (`client_id`).
//! `H`: layout e ordem de envio aguardam a captura do cliente 7662; a validação preparada
//! em `crates/wyd-server/tests/integracao/captura_restart.rs` lê a captura por
//! `WYD_CAPTURE_RESTART`.

use crate::quadro::validacao::wire_payload;

wire_payload!(
    UpdateScore,
    UpdateScore,
    152,
    [
        (12, level, i32),
        (16, ac, i32),
        (20, damage, i32),
        (24, merchant, u8),
        (25, attack_run, u8),
        (26, direction, u8),
        (27, chaos_rate, u8),
        (28, max_hp, i32),
        (32, max_mp, i32),
        (36, hp, i32),
        (40, mp, i32),
        (44, strength, i16),
        (46, intelligence, i16),
        (48, dexterity, i16),
        (50, constitution, i16),
        (52, special, [i16; 4]),
        (60, critical, u8),
        (61, save_mana, u8),
        (62, affect, [u16; 32]),
        (126, guild, u16),
        (128, guild_level, u16),
        (130, resist, [u8; 4]),
        (136, curr_hp, i32),
        (140, curr_mp, i32),
        (144, magic, i32),
        (148, tail, [u8; 4]),
    ]
);

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;
    use crate::quadro::campos::WirePayload;

    fn update_score() -> UpdateScore {
        UpdateScore {
            level: 50,
            ac: 100,
            damage: 150,
            merchant: 8,
            attack_run: 10,
            direction: 2,
            chaos_rate: 3,
            max_hp: 6100,
            max_mp: 2050,
            hp: 2,
            mp: 2050,
            strength: 35,
            intelligence: 20,
            dexterity: 21,
            constitution: 26,
            special: [1, 2, 3, 4],
            critical: 5,
            save_mana: 6,
            affect: [7; 32],
            guild: 11,
            guild_level: 12,
            resist: [1, 2, 3, 4],
            curr_hp: 2,
            curr_mp: 2050,
            magic: 1000,
            tail: [0xCC; 4],
        }
    }

    #[test]
    fn update_score_round_trip_e_offsets() {
        let score = update_score();
        assert_eq!(UpdateScore::WIRE_LEN, 152);
        assert_eq!(round_trip(score), score);
        let mut cru = vec![0u8; UpdateScore::WIRE_LEN];
        score.encode_into(&mut cru).expect("encode");
        assert_eq!(&cru[12..16], &50i32.to_le_bytes());
        assert_eq!(&cru[36..40], &2i32.to_le_bytes());
        assert_eq!(
            &cru[52..60],
            &[1i16, 2, 3, 4].map(i16::to_le_bytes).concat()
        );
        assert_eq!(cru[60], 5);
        assert_eq!(cru[61], 6);
        assert_eq!(&cru[62..66], &[7u16, 7].map(u16::to_le_bytes).concat());
        assert_eq!(&cru[126..130], &[11u16, 12].map(u16::to_le_bytes).concat());
        assert_eq!(&cru[130..134], &[1, 2, 3, 4]);
        assert_eq!(&cru[134..136], &[0u8; 2], "gap zerado");
        assert_eq!(&cru[136..140], &2i32.to_le_bytes());
        assert_eq!(&cru[140..144], &2050i32.to_le_bytes());
        assert_eq!(&cru[144..148], &1000i32.to_le_bytes());
        assert_eq!(&cru[148..152], &[0xCC; 4]);
    }
}
