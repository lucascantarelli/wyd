import { db } from "@/banco/db";

export interface CharacterProfile {
  character: {
    character_id: string;
    name: string;
    class: number;
    level: number;
    tier: string;
    content_version: number;
    guild_id: string | null;
    guild_name: string | null;
    guild_role: string | null;
  };
  equipment: {
    slot: number;
    item_index: number;
    qty: number;
    refine: number;
    ancient: boolean;
    gem_effect: number;
    gem_value: number;
    flags: number;
    name: string | null;
    kind_slug: string | null;
    grade: number | null;
    effect_names: string[] | null;
    stat_source: string | null;
  }[];
  skills: { category: number; skill_index: number; mastery: number; name: string | null }[];
}

/** Perfil público: a view não expõe conta, e-mail, IP, sessão nem ouro. */
export async function characterProfile(id: string): Promise<CharacterProfile | null> {
  if (!/^\d+$/.test(id)) return null;
  const [head, equipment, skills] = await Promise.all([
    db().query<CharacterProfile["character"]>(
      "SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role FROM game.v_character_armory WHERE character_id = $1",
      [id],
    ),
    db().query<CharacterProfile["equipment"][number]>(
      `SELECT e.slot, e.item_index, e.qty, e.refine, e.ancient, e.gem_effect, e.gem_value, e.flags,
              s.name, s.kind_slug, s.grade, s.effect_names, s.stat_source
         FROM game.v_character_equipment e
         LEFT JOIN content.v_item_sheet s ON s.item_index = e.item_index
        WHERE e.character_id = $1
        ORDER BY e.slot`,
      [id],
    ),
    db().query<CharacterProfile["skills"][number]>(
      `SELECT v.category, v.skill_index, v.mastery, c.name
         FROM game.v_character_skill v
         LEFT JOIN content.skill_catalog c ON c.skill_index = v.skill_index
        WHERE v.character_id = $1
        ORDER BY v.category, v.skill_index`,
      [id],
    ),
  ]);
  if (!head.rows[0]) return null;
  return { character: head.rows[0], equipment: equipment.rows, skills: skills.rows };
}
