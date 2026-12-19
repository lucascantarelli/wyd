import {
	type ConfiguracaoHttp,
	requisitarHttp,
} from "@/adaptadores/saida/http/cliente";
import type { Leitura } from "@/aplicacao/porta/leitura";

function baseAdmin(): string {
	return (process.env.WYD_ADMIN_URL ?? "http://127.0.0.1:3001").replace(
		/\/$/,
		"",
	);
}

async function adminGet<T>(
	path: string,
	configuracao?: Partial<ConfiguracaoHttp>,
): Promise<T | null> {
	try {
		const token = process.env.WYD_ADMIN_TOKEN?.trim();
		if (!token) return null;
		const resposta = await requisitarHttp(
			{
				url: `${baseAdmin()}${path}`,
				headers: {
					authorization: `Bearer ${token}`,
					"x-trace-id": `portal-${Date.now()}`,
				},
			},
			configuracao,
		);
		if (resposta.status < 200 || resposta.status >= 300) return null;
		const json = JSON.parse(resposta.corpo) as Record<string, unknown>;
		return (json.data ?? json) as T;
	} catch {
		return null;
	}
}

export class GatewayLeitura implements Leitura {
	private readonly configuracao: Partial<ConfiguracaoHttp>;

	constructor(configuracao: Partial<ConfiguracaoHttp> = {}) {
		this.configuracao = configuracao;
	}

	async homeStats() {
		const data = await adminGet<{
			characters: number;
			accounts: number;
			online: number;
			measured_at: string;
		}>("/stats", this.configuracao);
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
		>(`/news?limit=${limit}`, this.configuracao);
		return data ?? [];
	}
	async getNews(slug: string) {
		return adminGet<{
			slug: string;
			title: string;
			summary: string;
			body_md: string;
			published_at: string;
		}>(`/news/${encodeURIComponent(slug)}`, this.configuracao);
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
		>(`/ranking?limit=${limit}`, this.configuracao);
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
		}>("/launcher", this.configuracao);
	}
	async listGuides(category?: string) {
		const path = category
			? `/guides?category=${encodeURIComponent(category)}`
			: "/guides";
		const data = await adminGet<
			Array<{
				slug: string;
				category: string;
				title: string;
				published_at: string;
			}>
		>(path, this.configuracao);
		return data ?? [];
	}
	async getGuide(slug: string) {
		return adminGet<{
			slug: string;
			category: string;
			title: string;
			body_md: string;
			published_at: string;
		}>(`/guides/${encodeURIComponent(slug)}`, this.configuracao);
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
		}>(`/items/${index}`, this.configuracao);
	}
	async listMaps() {
		const data = await adminGet<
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
		>("/maps", this.configuracao);
		return data ?? [];
	}
	async search(query: string) {
		const data = await adminGet<{
			items: Array<{ item_index: number; name: string }>;
			guides: Array<{ slug: string; title: string }>;
			maps: Array<{ map_id: number; name: string }>;
		}>(`/search?q=${encodeURIComponent(query)}`, this.configuracao);
		return data ?? { items: [], guides: [], maps: [] };
	}
	async getCharacterArmory(id: string) {
		return adminGet<{
			character: Record<string, unknown>;
			equipment: Array<Record<string, unknown>>;
			skills: Array<Record<string, unknown>>;
		}>(`/characters/${encodeURIComponent(id)}/armory`, this.configuracao);
	}
}
