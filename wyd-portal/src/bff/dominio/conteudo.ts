import { comParametros, data, leitura, leituraOpcional } from "@/admin/leitura";

/**
 * Leitura pública do conteúdo pelo gateway (`G1`).
 *
 * Nada aqui abre pool: notícia, guia, catálogo, atlas, busca e a contagem da home vêm de
 * `GET /leitura/…` no `wyd-admin` (`planejamento-0.1.0/wyd-portal/docs/proposta-gateway-central.md`).
 * O gateway lê `portal` e `content` com o `GRANT` de `0039`; o papel `wyd_portal` continua sem
 * `USAGE` em `game` (`P-17`).
 */

/** Contagem da home, com o instante em que o gateway mediu. */
export async function homeStats() {
	const bruto = await leitura<{
		characters: number;
		accounts: number;
		online: number;
		measured_at: string;
	}>("/home");
	return {
		characters: bruto.characters,
		accounts: bruto.accounts,
		online: bruto.online,
		measuredAt: data(bruto.measured_at),
	};
}

export async function listPublicNews(limit = 20) {
	const linhas = await leitura<
		{
			id: string;
			slug: string;
			title: string;
			summary: string;
			published_at: string;
			pinned: boolean;
		}[]
	>(comParametros("/noticias", { limit }));
	return linhas.map((linha) => ({
		...linha,
		published_at: data(linha.published_at),
	}));
}

export async function getPublicNews(slug: string) {
	const linha = await leituraOpcional<{
		slug: string;
		title: string;
		summary: string;
		body_md: string;
		published_at: string;
	}>(`/noticias/${encodeURIComponent(slug)}`);
	return linha ? { ...linha, published_at: data(linha.published_at) } : null;
}

export async function rankings(limit = 20) {
	return leitura<
		{
			id: string;
			name: string;
			class: number;
			level: number;
			exp: string;
			guild_name: string | null;
		}[]
	>(comParametros("/ranking", { limit }));
}

export async function latestLauncher() {
	const linha = await leituraOpcional<{
		version: string;
		channel: string;
		manifest_url: string;
		manifest_sha256: string;
		notes_md: string;
		released_at: string;
	}>("/launcher");
	return linha ? { ...linha, released_at: data(linha.released_at) } : null;
}

export async function listGuides(category?: string) {
	const linhas = await leitura<
		{
			slug: string;
			category: string;
			title: string;
			published_at: string;
		}[]
	>(comParametros("/guias", { category }));
	return linhas.map((linha) => ({
		...linha,
		published_at: data(linha.published_at),
	}));
}

export async function getGuide(slug: string) {
	const linha = await leituraOpcional<{
		slug: string;
		category: string;
		title: string;
		body_md: string;
		published_at: string;
	}>(`/guias/${encodeURIComponent(slug)}`);
	return linha ? { ...linha, published_at: data(linha.published_at) } : null;
}

export async function getItemSheet(itemIndex: number) {
	/* Índice fora da faixa do cliente não chega ao gateway: é `404` na página, como antes. */
	if (!Number.isSafeInteger(itemIndex) || itemIndex < 0 || itemIndex > 32767)
		return null;
	return leituraOpcional<{
		item_index: number;
		name: string;
		kind_slug: string | null;
		grade: number;
		effect_names: string[];
		/** Nome do símbolo em `content.item_effect`, na ordem de `effect_names`; sem linha no mapa, o
		 *  próprio slug permanece, para nenhum efeito sumir da ficha. */
		effect_labels: string[];
		req_level: number;
		req_str: number;
		req_int: number;
		req_dex: number;
		req_con: number;
		stat_source: string;
	}>(`/itens/${itemIndex}`);
}

export async function atlas() {
	const linhas =
		await leitura<
			{
				map_id: number;
				name: string;
				region_id: string | null;
				teleports: {
					id: string;
					to_map_id: number;
					to_x: number;
					to_y: number;
				}[];
			}[]
		>("/atlas");
	return linhas;
}

/** Busca pública única: item, guia e mapa; o gateway aplica o mesmo `ILIKE` indexado. */
export async function search(term: string) {
	const q = term.trim();
	if (q.length < 2) return { items: [], guides: [], maps: [] };
	return leitura<{
		items: { item_index: number; name: string }[];
		guides: { slug: string; title: string }[];
		maps: { map_id: number; name: string }[];
	}>(comParametros("/busca", { q }));
}
