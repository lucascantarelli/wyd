import type { Leitura } from "@/aplicacao/porta/leitura";

export async function listarGuias(leitura: Leitura, category?: string) {
	const linhas = await leitura.listGuides(category);
	return linhas.map((linha) => ({
		...linha,
		published_at: new Date(linha.published_at),
	}));
}

export async function obterGuia(leitura: Leitura, slug: string) {
	const guia = await leitura.getGuide(slug);
	if (!guia) return null;
	return { ...guia, published_at: new Date(guia.published_at) };
}
