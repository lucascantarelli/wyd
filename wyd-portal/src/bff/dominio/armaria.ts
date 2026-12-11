import { leituraOpcional } from "@/admin/leitura";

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
 * Perfil público: o gateway não expõe conta, e-mail, IP, sessão nem ouro.
 *
 * A leitura é `GET /leitura/personagens/{id}/armaria` no `wyd-admin` (`G1`); o gateway lê
 * `portal.v_character_armory`, `portal.v_character_equipment` e `portal.v_character_skill`
 * (`0038`), que correm com os direitos do dono. O BFF não abre pool e `wyd_portal` continua sem
 * `USAGE` em `game`.
 */
export async function characterProfile(
	id: string,
): Promise<CharacterProfile | null> {
	if (!/^\d+$/.test(id)) return null;
	return leituraOpcional<CharacterProfile>(
		`/personagens/${encodeURIComponent(id)}/armaria`,
	);
}
