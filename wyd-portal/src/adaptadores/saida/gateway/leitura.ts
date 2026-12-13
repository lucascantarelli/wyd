import type { Leitura } from "@/aplicacao/porta/leitura";

const adminUrl = process.env.WYD_ADMIN_URL ?? "http://127.0.0.1:3001";

async function adminGet<T>(path: string): Promise<T | null> {
	try {
		const token = process.env.WYD_ADMIN_TOKEN?.trim();
		if (!token) return null;
		const response = await fetch(`${adminUrl}${path}`, {
			cache: "no-store",
			headers: {
				authorization: `Bearer ${token}`,
				"x-trace-id": `portal-${Date.now()}`,
			},
		});
		if (!response.ok) return null;
		const json = await response.json();
		return json.data ?? json;
	} catch {
		return null;
	}
}

export class GatewayLeitura implements Leitura {
	async homeStats() {
		const data = await adminGet<{
			characters: number;
			accounts: number;
			online: number;
			measured_at: string;
		}>("/stats");
		return (
			data ?? {
				characters: 0,
				accounts: 0,
				online: 0,
				measured_at: new Date().toISOString(),
			}
		);
	}
	async listNews(limit: number) {
		const data = await adminGet<
			Array<{
				id: number;
				slug: string;
				title: string;
				summary: string;
				published_at: string;
				pinned: boolean;
			}>
		>(`/news?limit=${limit}`);
		return data ?? [];
	}
	async getNews(slug: string) {
		return adminGet<{
			slug: string;
			title: string;
			summary: string;
			body_md: string;
			published_at: string;
		}>(`/news/${encodeURIComponent(slug)}`);
	}
	async listRanking(limit: number) {
		const data = await adminGet<
			Array<{
				id: number;
				name: string;
				class: number;
				level: number;
				exp: number;
				guild_name: string | null;
			}>
		>(`/ranking?limit=${limit}`);
		return data ?? [];
	}
	async getLauncher() {
		return adminGet<{
			version: string;
			channel: string;
			manifest_url: string;
			manifest_sha256: string;
			notes_md: string;
			released_at: string;
		}>("/launcher");
	}
	async listGuides(category?: string) {
		const path = category
			? `/guides?category=${encodeURIComponent(category)}`
			: "/guides";
		const data =
			await adminGet<
				Array<{
					slug: string;
					category: string;
					title: string;
					published_at: string;
				}>
			>(path);
		return data ?? [];
	}
	async getGuide(slug: string) {
		return adminGet<{
			slug: string;
			category: string;
			title: string;
			body_md: string;
			published_at: string;
		}>(`/guides/${encodeURIComponent(slug)}`);
	}
	async getItem(index: number) {
		return adminGet<{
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
		}>(`/items/${index}`);
	}
	async listMaps() {
		const data =
			await adminGet<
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
			>("/maps");
		return data ?? [];
	}
	async search(query: string) {
		const data = await adminGet<{
			items: Array<{ item_index: number; name: string }>;
			guides: Array<{ slug: string; title: string }>;
			maps: Array<{ map_id: number; name: string }>;
		}>(`/search?q=${encodeURIComponent(query)}`);
		return data ?? { items: [], guides: [], maps: [] };
	}
	async getCharacterArmory(id: string) {
		return adminGet<{
			character: Record<string, unknown>;
			equipment: Array<Record<string, unknown>>;
			skills: Array<Record<string, unknown>>;
		}>(`/characters/${id}/armory`);
	}
}
