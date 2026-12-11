//! Ficha pública do personagem: cabeçalho, equipamento e skills, pelas views de `portal`.
//!
//! As views (`0038`) correm com os direitos do dono, então `wyd_portal` continua sem `USAGE` em
//! `game`; o gateway lê `portal.v_character_armory`, `portal.v_character_equipment` e
//! `portal.v_character_skill`.

use super::super::Banco;
use super::no_prazo;
use crate::acoes::conteudo::{
    Equipamento, ErroConteudo, FichaPersonagem, PersonagemPublico, SkillPublica,
};

const SQL_CABECALHO: &str = "SELECT character_id::text, name, class::int, level::int, tier, \
            content_version::int, guild_id::text, guild_name, guild_role \
       FROM portal.v_character_armory WHERE character_id = $1::bigint";

const SQL_EQUIPAMENTO: &str = concat!(
    "SELECT e.slot::int, e.item_index::int, e.qty::int, e.refine::int, e.ancient, \
            e.gem_effect::int, e.gem_value::int, e.flags::int, \
            s.name, s.kind_slug, s.grade::int, s.effect_names, ",
    rotulos_efeito!(s),
    ", s.stat_source \
       FROM portal.v_character_equipment e \
       LEFT JOIN content.v_item_sheet s ON s.item_index = e.item_index \
      WHERE e.character_id = $1::bigint ORDER BY e.slot"
);

const SQL_SKILLS: &str =
    "SELECT v.category::int, v.skill_index::int, v.mastery::int, c.name, l.name \
       FROM portal.v_character_skill v \
       LEFT JOIN content.skill_catalog c ON c.skill_index = v.skill_index \
       LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug AND l.enabled \
      WHERE v.character_id = $1::bigint ORDER BY v.category, v.skill_index";

/// Linha do cabeçalho, na ordem de [`SQL_CABECALHO`].
type LinhaCabecalho = (
    String,
    String,
    i32,
    i32,
    String,
    i32,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// Linha de equipamento, na ordem de [`SQL_EQUIPAMENTO`].
type LinhaEquipamento = (
    i32,
    i32,
    i32,
    i32,
    bool,
    i32,
    i32,
    i32,
    Option<String>,
    Option<String>,
    Option<i32>,
    Option<Vec<String>>,
    Option<Vec<String>>,
    Option<String>,
);

/// Linha de skill, na ordem de [`SQL_SKILLS`].
type LinhaSkill = (i32, i32, i32, Option<String>, Option<String>);

impl Banco {
    /// Ficha pública do personagem; ausente ou apagado é `404`.
    pub(crate) async fn ficha_personagem(&self, id: &str) -> Result<FichaPersonagem, ErroConteudo> {
        let cabecalho: Option<LinhaCabecalho> = no_prazo(
            sqlx::query_as(SQL_CABECALHO)
                .bind(id)
                .fetch_optional(&self.pool),
        )
        .await?;
        let cabecalho = cabecalho.ok_or(ErroConteudo::Ausente)?;
        let equipamento: Vec<LinhaEquipamento> = no_prazo(
            sqlx::query_as(SQL_EQUIPAMENTO)
                .bind(id)
                .fetch_all(&self.pool),
        )
        .await?;
        let skills: Vec<LinhaSkill> =
            no_prazo(sqlx::query_as(SQL_SKILLS).bind(id).fetch_all(&self.pool)).await?;
        Ok(FichaPersonagem {
            character: PersonagemPublico {
                character_id: cabecalho.0,
                name: cabecalho.1,
                class: cabecalho.2,
                level: cabecalho.3,
                tier: cabecalho.4,
                content_version: cabecalho.5,
                guild_id: cabecalho.6,
                guild_name: cabecalho.7,
                guild_role: cabecalho.8,
            },
            equipment: equipamento
                .into_iter()
                .map(|linha| Equipamento {
                    slot: linha.0,
                    item_index: linha.1,
                    qty: linha.2,
                    refine: linha.3,
                    ancient: linha.4,
                    gem_effect: linha.5,
                    gem_value: linha.6,
                    flags: linha.7,
                    name: linha.8,
                    kind_slug: linha.9,
                    grade: linha.10,
                    effect_names: linha.11,
                    effect_labels: linha.12,
                    stat_source: linha.13,
                })
                .collect(),
            skills: skills
                .into_iter()
                .map(
                    |(category, skill_index, mastery, name, lineage_name)| SkillPublica {
                        category,
                        skill_index,
                        mastery,
                        name,
                        lineage_name,
                    },
                )
                .collect(),
        })
    }
}
