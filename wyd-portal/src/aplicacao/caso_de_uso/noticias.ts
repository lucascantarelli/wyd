import type { Leitura } from "@/aplicacao/porta/leitura";

export async function listarNoticias(leitura: Leitura, limit: number) {
	const linhas = await leitura.listNews(limit);
	return linhas.map((linha) => ({
		...linha,
		published_at: new Date(linha.published_at),
	}));
}

export async function obterNoticia(leitura: Leitura, slug: string) {
	const noticia = await leitura.getNews(slug);
	if (!noticia) return null;
	return { ...noticia, published_at: new Date(noticia.published_at) };
}
