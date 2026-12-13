/** Formatação pura do mercado. */

export function money(value: string | number): string {
	return new Intl.NumberFormat("pt-BR").format(Number(value));
}

export function dataHora(value: string | Date | null | undefined): string {
	return value ? new Date(value).toLocaleString("pt-BR") : "—";
}

/** Texto legível do aviso; usa o item ou o valor que o aviso referencia. */
export function textoNotificacao(notificacao: {
	kind: string;
	item_name?: string | null;
	amount?: string | number | null;
}): string {
	const textos: Record<string, string> = {
		lance_recebido: "Lance recebido",
		lance_superado: "Seu lance foi superado",
		arrematado: "Você arrematou o item",
		vendido: "Você vendeu o item",
		expirado: "Leilão expirado",
		disputa_aberta: "Disputa aberta",
		disputa_decidida: "Disputa decidida",
		avaliacao_recebida: "Avaliação recebida",
	};
	const base = textos[notificacao.kind];
	if (!base) return notificacao.kind;
	const detalhe =
		notificacao.item_name?.trim() ||
		(notificacao.amount === null || notificacao.amount === undefined
			? ""
			: `${money(notificacao.amount)} créditos`);
	return detalhe ? `${base}: ${detalhe}` : base;
}

/** Nome legível do tipo de anúncio; valor desconhecido volta como veio. */
export function tipoAnuncio(kind: string): string {
	if (kind === "leilao") return "Leilão";
	if (kind === "venda") return "Venda direta";
	return kind;
}
