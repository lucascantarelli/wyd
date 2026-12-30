//! Leitura do estado do Mortal/Arch para as regras de transformação.

use sqlx::{PgConnection, Row};
use wyd_core::dominio::arch::{EstadoDeArch, QuestArch, VAGA_ARCH};
use wyd_core::modelo::personagem::ItemResumo;

use super::item::item_de_linha;

/// Lê tier, nível, nome, quests da cadeia, equipamento e vaga 1 do personagem.
pub(crate) async fn estado_arch(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<EstadoDeArch>, sqlx::Error> {
    let linha = sqlx::query(
        "SELECT c.name, c.tier, c.level,
                NOT EXISTS (
                    SELECT 1 FROM game.character o
                     WHERE o.account_id = c.account_id AND o.slot = $2
                       AND o.deleted_at IS NULL
                ) AS vaga_livre,
                EXISTS (
                    SELECT 1 FROM game.character_quest q
                     WHERE q.character_id = c.id AND q.quest_code = $3
                       AND q.completed_at IS NOT NULL
                ) AS quest_1,
                EXISTS (
                    SELECT 1 FROM game.character_quest q
                     WHERE q.character_id = c.id AND q.quest_code = $4
                       AND q.completed_at IS NOT NULL
                ) AS quest_2
           FROM game.character c
          WHERE c.id = $1 AND c.deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(VAGA_ARCH)
    .bind(QuestArch::ProcurarVidaEterna.codigo())
    .bind(QuestArch::NovoComeco.codigo())
    .fetch_optional(&mut *conn)
    .await?;
    let Some(linha) = linha else {
        return Ok(None);
    };
    let tier: String = linha.try_get("tier")?;
    let itens = sqlx::query(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 AND slot BETWEEN 1 AND 79
          ORDER BY slot",
    )
    .bind(character_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut equip = [ItemResumo::VAZIO; 16];
    let mut mochila = [ItemResumo::VAZIO; 64];
    for item in itens {
        let slot: i16 = item.try_get("slot")?;
        match usize::try_from(slot) {
            Ok(slot) if (1..16).contains(&slot) => equip[slot] = item_de_linha(&item)?,
            Ok(slot) if (16..80).contains(&slot) => {
                mochila[slot - 16] = item_de_linha(&item)?;
            }
            _ => {}
        }
    }
    Ok(Some(EstadoDeArch {
        nome: linha.try_get("name")?,
        mortal: tier.eq_ignore_ascii_case("mortal"),
        nivel: linha.try_get("level")?,
        quests: [linha.try_get("quest_1")?, linha.try_get("quest_2")?],
        equip,
        mochila,
        vaga_1_livre: linha.try_get("vaga_livre")?,
    }))
}
