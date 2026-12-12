/** Tipos puros da armaria. */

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
		effect_labels: string[] | null;
		stat_source: string | null;
	}[];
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
