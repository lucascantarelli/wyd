//! Leitura dos personagens de uma conta para a seleção e a entrada em cena.
//!
//! Junta o estado 1:1 de status/scores/especiais/atalhos e carrega os oito
//! primeiros blocos de itens (0–15 equipamento, 16–79 mochila). Excluídos ficam
//! de fora; a ordem é a vaga do cliente.

use sqlx::{PgConnection, Row};
use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo, ScoreResumo};

const CONSULTA_PERSONAGENS: &str = r#"
SELECT c.id, c.account_id, c.slot, c.name, c.class, c.level, c.exp, c.coin, c.magic,
       c.learned_skill_mask, c.score_bonus, c.special_bonus, c.skill_bonus, c.critical, c.save_mana,
       COALESCE(c.recall_x, 0)::smallint AS recall_x, COALESCE(c.recall_y, 0)::smallint AS recall_y,
       COALESCE(c.pos_x, 0)::smallint AS pos_x, COALESCE(c.pos_y, 0)::smallint AS pos_y,
       c.last_city,
       COALESCE(st.hp, 0) AS hp, COALESCE(st.mp, 0) AS mp,
       COALESCE(st.hp_max, 0) AS hp_max, COALESCE(st.mp_max, 0) AS mp_max,
       COALESCE(st.regen_hp, 0)::smallint AS regen_hp,
       COALESCE(st.regen_mp, 0)::smallint AS regen_mp,
       COALESCE(st.resist_fire, 0)::smallint AS resist_fire,
       COALESCE(st.resist_ice, 0)::smallint AS resist_ice,
       COALESCE(st.resist_thunder, 0)::smallint AS resist_thunder,
       COALESCE(st.resist_magic, 0)::smallint AS resist_magic,
       COALESCE(sc.base_ac, 0) AS base_ac, COALESCE(sc.base_damage, 0) AS base_damage,
       COALESCE(sc.base_attack_run, 0)::smallint AS base_attack_run,
       COALESCE(sc.base_direction, 0)::smallint AS base_direction,
       COALESCE(sc.base_chaos_rate, 0)::smallint AS base_chaos_rate,
       COALESCE(sc.base_str, 0)::smallint AS base_str, COALESCE(sc.base_int, 0)::smallint AS base_int,
       COALESCE(sc.base_dex, 0)::smallint AS base_dex, COALESCE(sc.base_con, 0)::smallint AS base_con,
       COALESCE(sc.current_ac, 0) AS current_ac, COALESCE(sc.current_damage, 0) AS current_damage,
       COALESCE(sc.current_attack_run, 0)::smallint AS current_attack_run,
       COALESCE(sc.current_direction, 0)::smallint AS current_direction,
       COALESCE(sc.current_chaos_rate, 0)::smallint AS current_chaos_rate,
       COALESCE(sc.current_str, 0)::smallint AS current_str,
       COALESCE(sc.current_int, 0)::smallint AS current_int,
       COALESCE(sc.current_dex, 0)::smallint AS current_dex,
       COALESCE(sc.current_con, 0)::smallint AS current_con,
       COALESCE(sp.special_1, 0) AS special_1, COALESCE(sp.special_2, 0) AS special_2,
       COALESCE(sp.special_3, 0) AS special_3, COALESCE(sp.special_4, 0) AS special_4,
       COALESCE(ss.slot_1, 255)::smallint AS slot_1, COALESCE(ss.slot_2, 255)::smallint AS slot_2,
       COALESCE(ss.slot_3, 255)::smallint AS slot_3, COALESCE(ss.slot_4, 255)::smallint AS slot_4
  FROM game.character c
  LEFT JOIN game.character_status st ON st.character_id = c.id
  LEFT JOIN game.character_scores sc ON sc.character_id = c.id
  LEFT JOIN game.character_special sp ON sp.character_id = c.id
  LEFT JOIN game.character_short_skill ss ON ss.character_id = c.id
 WHERE c.account_id = $1 AND c.deleted_at IS NULL
 ORDER BY c.slot
"#;

const CONSULTA_ITENS: &str = r#"
SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value
  FROM game.character_item
 WHERE character_id = $1
 ORDER BY slot
"#;

fn u8_de_i16(valor: i16) -> u8 {
    u8::try_from(valor).unwrap_or(0)
}

fn i16_de_i32(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(0)
}

/// Lista os personagens vivos da conta na ordem da vaga usando a conexão dada.
///
/// # Errors
///
/// Devolve o erro do driver quando a consulta falha.
pub(crate) async fn personagens_por_conta(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<Vec<PersonagemResumo>, sqlx::Error> {
    let linhas = sqlx::query(CONSULTA_PERSONAGENS)
        .bind(account_id)
        .fetch_all(&mut *conn)
        .await?;
    let mut personagens = Vec::with_capacity(linhas.len());
    for linha in linhas {
        let id: i64 = linha.try_get("id")?;
        let mut equip = [ItemResumo::VAZIO; 16];
        let mut carry = [ItemResumo::VAZIO; 64];
        let itens = sqlx::query(CONSULTA_ITENS)
            .bind(id)
            .fetch_all(&mut *conn)
            .await?;
        for item in itens {
            let slot: i16 = item.try_get("slot")?;
            let ancient: bool = item.try_get("ancient")?;
            let item_index: i32 = item.try_get("item_index")?;
            let qty: i32 = item.try_get("qty")?;
            let refine: i16 = item.try_get("refine")?;
            let gem_effect: i16 = item.try_get("gem_effect")?;
            let gem_value: i16 = item.try_get("gem_value")?;
            let resumo = ItemResumo {
                index: i16_de_i32(item_index),
                qty,
                refine: u8_de_i16(refine),
                ancient,
                gem_effect: u8_de_i16(gem_effect),
                gem_value: u8_de_i16(gem_value),
            };
            if (0..16).contains(&slot) {
                equip[usize::from(slot as u8)] = resumo;
            } else if (16..80).contains(&slot) {
                carry[usize::from((slot - 16) as u8)] = resumo;
            }
        }
        let hp: i32 = linha.try_get("hp")?;
        let mp: i32 = linha.try_get("mp")?;
        let hp_max: i32 = linha.try_get("hp_max")?;
        let mp_max: i32 = linha.try_get("mp_max")?;
        let level: i32 = linha.try_get("level")?;
        let special = [
            i16_de_i32(linha.try_get("special_1")?),
            i16_de_i32(linha.try_get("special_2")?),
            i16_de_i32(linha.try_get("special_3")?),
            i16_de_i32(linha.try_get("special_4")?),
        ];
        let base_score = ScoreResumo {
            level,
            ac: linha.try_get("base_ac")?,
            damage: linha.try_get("base_damage")?,
            attack_run: u8_de_i16(linha.try_get("base_attack_run")?),
            direction: u8_de_i16(linha.try_get("base_direction")?),
            chaos_rate: u8_de_i16(linha.try_get("base_chaos_rate")?),
            max_hp: hp_max,
            max_mp: mp_max,
            hp,
            mp,
            strength: linha.try_get("base_str")?,
            intelligence: linha.try_get("base_int")?,
            dexterity: linha.try_get("base_dex")?,
            constitution: linha.try_get("base_con")?,
            special,
            ..ScoreResumo::default()
        };
        let current_score = ScoreResumo {
            level,
            ac: linha.try_get("current_ac")?,
            damage: linha.try_get("current_damage")?,
            attack_run: u8_de_i16(linha.try_get("current_attack_run")?),
            direction: u8_de_i16(linha.try_get("current_direction")?),
            chaos_rate: u8_de_i16(linha.try_get("current_chaos_rate")?),
            max_hp: hp_max,
            max_mp: mp_max,
            hp,
            mp,
            strength: linha.try_get("current_str")?,
            intelligence: linha.try_get("current_int")?,
            dexterity: linha.try_get("current_dex")?,
            constitution: linha.try_get("current_con")?,
            special,
            ..ScoreResumo::default()
        };
        let short_skill = [
            u8_de_i16(linha.try_get("slot_1")?),
            u8_de_i16(linha.try_get("slot_2")?),
            u8_de_i16(linha.try_get("slot_3")?),
            u8_de_i16(linha.try_get("slot_4")?),
        ];
        let account_id: i64 = linha.try_get("account_id")?;
        personagens.push(PersonagemResumo {
            character_id: CharacterId::novo(u64::try_from(id).unwrap_or(0)),
            account_id: AccountId::novo(u64::try_from(account_id).unwrap_or(0)),
            slot: linha.try_get("slot")?,
            name: linha.try_get("name")?,
            class: linha.try_get("class")?,
            level,
            exp: linha.try_get("exp")?,
            coin: linha.try_get("coin")?,
            magic: linha.try_get("magic")?,
            learned_skill_mask: linha.try_get("learned_skill_mask")?,
            score_bonus: linha.try_get("score_bonus")?,
            special_bonus: linha.try_get("special_bonus")?,
            skill_bonus: linha.try_get("skill_bonus")?,
            critical: linha.try_get("critical")?,
            save_mana: linha.try_get("save_mana")?,
            recall_x: linha.try_get("recall_x")?,
            recall_y: linha.try_get("recall_y")?,
            pos_x: linha.try_get("pos_x")?,
            pos_y: linha.try_get("pos_y")?,
            last_city: linha.try_get("last_city")?,
            hp,
            mp,
            hp_max,
            mp_max,
            regen_hp: linha.try_get("regen_hp")?,
            regen_mp: linha.try_get("regen_mp")?,
            resist: [
                linha.try_get("resist_fire")?,
                linha.try_get("resist_ice")?,
                linha.try_get("resist_thunder")?,
                linha.try_get("resist_magic")?,
            ],
            base_score,
            current_score,
            special,
            short_skill,
            equip,
            carry,
        });
    }
    Ok(personagens)
}
