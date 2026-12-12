/** Porta de leitura do portal. Define as operações de leitura que os casos de uso
 *  chamam. A implementação real vive em adaptadores/saida/gateway/. */

export interface Leitura {
	homeStats(): Promise<{
		characters: number;
		accounts: number;
		online: number;
		measured_at: string;
	}>;
	listNews(limit: number): Promise<
		Array<{
			id: number;
			slug: string;
			title: string;
			summary: string;
			published_at: string;
			pinned: boolean;
		}>
	>;
	getNews(slug: string): Promise<{
		slug: string;
		title: string;
		summary: string;
		body_md: string;
		published_at: string;
	} | null>;
	listRanking(limit: number): Promise<
		Array<{
			id: number;
			name: string;
			class: number;
			level: number;
			exp: number;
			guild_name: string | null;
		}>
	>;
	getLauncher(): Promise<{
		version: string;
		channel: string;
		manifest_url: string;
		manifest_sha256: string;
		notes_md: string;
		released_at: string;
	} | null>;
	listGuides(category?: string): Promise<
		Array<{
			slug: string;
			category: string;
			title: string;
			published_at: string;
		}>
	>;
	getGuide(slug: string): Promise<{
		slug: string;
		category: string;
		title: string;
		body_md: string;
		published_at: string;
	} | null>;
	getItem(index: number): Promise<{
		item_index: number;
		name: string;
		kind_slug: string | null;
		grade: number | null;
		effect_names: string[] | null;
		effect_labels: string[] | null;
		req_level: number;
		req_str: number;
		req_int: number;
		req_dex: number;
		req_con: number;
		stat_source: string;
	} | null>;
	listMaps(): Promise<
		Array<{
			map_id: number;
			name: string;
			region_id: number | null;
			teleports: Array<{
				id: number;
				to_map_id: number;
				to_x: number;
				to_y: number;
			}>;
		}>
	>;
	search(query: string): Promise<{
		items: Array<{ item_index: number; name: string }>;
		guides: Array<{ slug: string; title: string }>;
		maps: Array<{ map_id: number; name: string }>;
	}>;
	getCharacterArmory(id: string): Promise<{
		character: Record<string, unknown>;
		equipment: Array<Record<string, unknown>>;
		skills: Array<Record<string, unknown>>;
	} | null>;
}
