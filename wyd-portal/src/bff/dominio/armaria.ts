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
		/** Nome do símbolo em `content.item_effect`, na ordem de `effect_names`; sem linha no mapa,
		 *  o próprio slug permanece, para nenhum efeito sumir da ficha. */
		effect_labels: string[] | null;
		stat_source: string | null;
	}[];
	/** `category` é bloco de índice (`skill_index / 64`, view `0029`), não classe nem linhagem. O nome
	 *  da linhagem vem do catálogo (`content.skill_lineage`); skill fora do mapa fica `null` e a ficha
	 *  diz que o catálogo não tem a linhagem. */
	skills: {
		category: number;
		skill_index: number;
		mastery: number;
		name: string | null;
		lineage_name: string | null;
	}[];
}

export type Character = CharacterProfile["character"];
export type EquipmentItem = CharacterProfile["equipment"][number];
export type Skill = CharacterProfile["skills"][number];

/**
 * Perfil público: a view não expõe conta, e-mail, IP, sessão nem ouro.
 *
 * As três leituras passam por `portal` (`0038`): `wyd_portal` não tem `USAGE` em `game`, então
 * apontar para `game.v_character_*` devolvia `42501` em produção e só não aparecia no E2E enquanto
 * ele conectava como superusuário.
 */
export async function characterProfile(
	id: string,
): Promise<CharacterProfile | null> {
	if (!/^\d+$/.test(id)) return null;
	const [head, equipment, skills] = await Promise.all([
		db().query<CharacterProfile["character"]>(
			"SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role FROM portal.v_character_armory WHERE character_id = $1",
			[id],
		),
		db().query<CharacterProfile["equipment"][number]>(
			`SELECT e.slot, e.item_index, e.qty, e.refine, e.ancient, e.gem_effect, e.gem_value, e.flags,
              s.name, s.kind_slug, s.grade, s.effect_names, s.stat_source,
              (SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord)
                 FROM unnest(s.effect_names) WITH ORDINALITY AS u(slug, ord)
                 LEFT JOIN content.item_effect f ON f.slug = u.slug) AS effect_labels
         FROM portal.v_character_equipment e
         LEFT JOIN content.v_item_sheet s ON s.item_index = e.item_index
        WHERE e.character_id = $1
        ORDER BY e.slot`,
			[id],
		),
		db().query<CharacterProfile["skills"][number]>(
			`SELECT v.category, v.skill_index, v.mastery, c.name, l.name AS lineage_name
         FROM portal.v_character_skill v
         LEFT JOIN content.skill_catalog c ON c.skill_index = v.skill_index
         LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug AND l.enabled
        WHERE v.character_id = $1
        ORDER BY v.category, v.skill_index`,
			[id],
		),
	]);
	if (!head.rows[0]) return null;
	return {
		character: head.rows[0],
		equipment: equipment.rows,
		skills: skills.rows,
	};
}
