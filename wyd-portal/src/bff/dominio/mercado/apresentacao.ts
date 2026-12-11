/** Crédito formatado em pt-BR, sem casas decimais: `1234` vira `1.234`. */
export function money(value: string | number): string {
	return new Intl.NumberFormat("pt-BR").format(Number(value));
}

/** Data e hora em pt-BR; ausente vira travessão. */
export function dataHora(value: string | Date | null | undefined): string {
	return value ? new Date(value).toLocaleString("pt-BR") : "—";
}
